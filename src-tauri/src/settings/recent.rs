//! Local MRU history. IDs live only in Rust memory; paths are never IPC inputs.
use super::{SettingsError, create_temporary, directory_present, read_config_bounded};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

const FILE: &str = "recent.conf";
const MAX_ENTRIES: usize = 20;
const MAX_PATH: usize = 4096;
const MAX_BYTES: usize = 128 * 1024;

#[derive(Clone, Debug)]
struct Entry {
    id: u32,
    path: PathBuf,
}

#[derive(Clone, Debug)]
struct History {
    enabled: bool,
    entries: Vec<Entry>,
    next_id: u32,
    record_failed: bool,
}

// Only display metadata crosses IPC, not a path accepted by a reader command.
pub(crate) type Snapshot = (bool, Vec<(u32, String, String)>, bool);

impl Default for History {
    fn default() -> Self {
        Self {
            enabled: true,
            entries: Vec::new(),
            next_id: 1,
            record_failed: false,
        }
    }
}

fn valid_path(path: &Path) -> bool {
    path.is_absolute()
        && path
            .to_str()
            .is_some_and(|s| s.len() <= MAX_PATH && !s.chars().any(char::is_control))
        && path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|name| crate::document::validate(name, "").is_ok())
}

impl History {
    fn record(&mut self, path: &Path) -> Result<bool, SettingsError> {
        if !self.enabled || !valid_path(path) {
            return Ok(false);
        }
        if let Some(index) = self
            .entries
            .iter()
            .position(|entry| entry.path.as_path() == path)
        {
            if index == 0 {
                return Ok(false);
            }
            let entry = self.entries.remove(index);
            self.entries.insert(0, entry);
        } else {
            let id = self.next_id;
            self.next_id = id.checked_add(1).ok_or(SettingsError::Busy)?;
            self.entries.insert(
                0,
                Entry {
                    id,
                    path: path.to_owned(),
                },
            );
            self.entries.truncate(MAX_ENTRIES);
        }
        Ok(true)
    }

    fn decode(bytes: &[u8]) -> Result<Self, SettingsError> {
        if bytes.len() > MAX_BYTES {
            return Err(SettingsError::TooLarge);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| SettingsError::InvalidFormat)?;
        let mut lines = text.lines();
        match lines.next() {
            Some("version=1") => {}
            Some(line) if line.starts_with("version=") => {
                return Err(SettingsError::UnsupportedVersion);
            }
            _ => return Err(SettingsError::InvalidFormat),
        }
        let enabled = match lines.next() {
            Some("enabled=true") => true,
            Some("enabled=false") => false,
            _ => return Err(SettingsError::InvalidFormat),
        };
        let mut history = Self {
            enabled,
            ..Self::default()
        };
        for line in lines {
            let path = PathBuf::from(line);
            if !enabled
                || history.entries.len() >= MAX_ENTRIES
                || !valid_path(&path)
                || history.entries.iter().any(|entry| entry.path == path)
            {
                return Err(SettingsError::InvalidFormat);
            }
            history.entries.push(Entry {
                id: history.next_id,
                path,
            });
            history.next_id += 1;
        }
        Ok(history)
    }

    fn encode(&self) -> String {
        let mut text = format!("version=1\nenabled={}\n", self.enabled);
        for entry in &self.entries {
            // Only valid UTF-8 paths can enter the store.
            text.push_str(entry.path.to_str().expect("validated path"));
            text.push('\n');
        }
        text
    }

    fn snapshot(&self) -> Snapshot {
        (
            self.enabled,
            self.entries
                .iter()
                .map(|entry| {
                    (
                        entry.id,
                        entry
                            .path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                        entry
                            .path
                            .parent()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default(),
                    )
                })
                .collect(),
            self.record_failed,
        )
    }
}

fn load(directory: &Path) -> Result<History, SettingsError> {
    match read_config_bounded(directory, FILE, MAX_BYTES)? {
        Some(bytes) => History::decode(&bytes),
        None => Ok(History::default()),
    }
}

pub(crate) struct RecentStore {
    directory: Option<PathBuf>,
    state: Mutex<Result<History, SettingsError>>,
}

impl RecentStore {
    pub(crate) fn new(directory: Option<PathBuf>) -> Self {
        let directory = directory.filter(|p| p.is_absolute());
        let state = directory
            .as_deref()
            .ok_or(SettingsError::Unavailable)
            .and_then(load);
        Self {
            directory,
            state: Mutex::new(state),
        }
    }

    fn persist(&self, history: &History) -> Result<(), SettingsError> {
        let directory = self
            .directory
            .as_deref()
            .ok_or(SettingsError::Unavailable)?;
        load(directory)?; // Preserve malformed/unknown files instead of overwriting.
        fs::create_dir_all(directory)?;
        if !directory_present(directory)? {
            return Err(SettingsError::Unavailable);
        }
        let (temporary, mut file) = create_temporary(directory)?;
        let written = file
            .write_all(history.encode().as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);
        let result = written
            .map_err(SettingsError::from)
            .and_then(|()| load(directory).map(|_| ()))
            .and_then(|()| {
                fs::rename(&temporary, directory.join(FILE)).map_err(SettingsError::from)
            });
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result
    }

    fn change(
        &self,
        action: impl FnOnce(&mut History) -> Result<bool, SettingsError>,
    ) -> Result<Snapshot, SettingsError> {
        let mut state = self.state.lock().map_err(|_| SettingsError::Busy)?;
        let mut next = state.as_ref().map_err(|e| *e)?.clone();
        if action(&mut next)? {
            self.persist(&next)?;
            next.record_failed = false;
            *state = Ok(next);
        }
        Ok(state.as_ref().map_err(|e| *e)?.snapshot())
    }

    pub(crate) fn snapshot(&self) -> Result<Snapshot, SettingsError> {
        let state = self.state.lock().map_err(|_| SettingsError::Busy)?;
        Ok(state.as_ref().map_err(|e| *e)?.snapshot())
    }

    pub(crate) fn record(&self, path: &Path) -> Result<(), SettingsError> {
        let result = self.change(|history| history.record(path)).map(|_| ());
        if result.is_err()
            && let Ok(mut state) = self.state.lock()
            && let Ok(history) = state.as_mut()
        {
            history.record_failed = true;
        }
        result
    }

    pub(crate) fn path(&self, id: u32) -> Result<PathBuf, String> {
        let state = self.state.lock().map_err(|_| "Histórico indisponível.")?;
        let history = state.as_ref().map_err(|_| "Histórico indisponível.")?;
        history
            .entries
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| entry.path.clone())
            .ok_or_else(|| "Documento não está mais no histórico.".into())
    }

    pub(crate) fn remove(&self, id: u32) -> Result<Snapshot, SettingsError> {
        self.change(|history| {
            let before = history.entries.len();
            history.entries.retain(|entry| entry.id != id);
            Ok(before != history.entries.len())
        })
    }

    pub(crate) fn clear(&self) -> Result<Snapshot, SettingsError> {
        self.change(|history| {
            let changed = !history.entries.is_empty();
            history.entries.clear();
            Ok(changed)
        })
    }

    pub(crate) fn set_enabled(&self, enabled: bool) -> Result<Snapshot, SettingsError> {
        self.change(|history| {
            let changed = enabled != history.enabled;
            history.enabled = enabled;
            if !enabled {
                history.entries.clear();
            }
            Ok(changed)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::TestDirectory;

    #[test]
    fn history_is_bounded_deduplicated_and_persistent() {
        let root = TestDirectory::new();
        let store = RecentStore::new(Some(root.0.clone()));
        for n in 0..25 {
            store.record(&root.0.join(format!("{n}.md"))).unwrap();
        }
        let (_, entries, _) = store.snapshot().unwrap();
        assert_eq!(entries.len(), 20);
        assert_eq!(entries[0].1, "24.md");
        let id = entries[19].0;
        store.record(&root.0.join("5.md")).unwrap();
        assert_eq!(store.snapshot().unwrap().1[0].0, id);
        let reopened = RecentStore::new(Some(root.0.clone()));
        assert_eq!(reopened.snapshot().unwrap().1[0].1, "5.md");
        store.remove(id).unwrap();
        assert!(store.path(id).is_err());
        store.clear().unwrap();
        assert!(store.snapshot().unwrap().1.is_empty());
    }

    #[test]
    fn disable_clears_and_prevents_future_records_without_deleting_documents() {
        let root = TestDirectory::new();
        let path = root.0.join("ação.md");
        fs::write(&path, "original").unwrap();
        let store = RecentStore::new(Some(root.0.clone()));
        store.record(&path).unwrap();
        assert_eq!(store.set_enabled(false).unwrap(), (false, vec![], false));
        store.record(&path).unwrap();
        let reopened = RecentStore::new(Some(root.0.clone()));
        assert_eq!(reopened.snapshot().unwrap(), (false, vec![], false));
        assert_eq!(fs::read_to_string(path).unwrap(), "original");
    }

    #[test]
    fn invalid_schema_and_paths_are_not_accepted_or_overwritten() {
        let root = TestDirectory::new();
        assert!(History::decode(b"version=1\nenabled=true\nrelative.md\n").is_err());
        let path = root.0.join(FILE);
        fs::write(&path, "version=2\n").unwrap();
        let store = RecentStore::new(Some(root.0.clone()));
        assert!(store.record(&root.0.join("a.md")).is_err());
        assert!(store.clear().is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "version=2\n");
    }
}
