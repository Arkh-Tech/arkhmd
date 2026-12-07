//! Opt-in local session checkpoint. No HTML, search terms or resource grants.
use super::{
    SettingsError, SettingsStore, create_temporary, directory_present, read_config_bounded,
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

const FILE: &str = "session.conf";
const MAX_BYTES: usize = 512 * 1024;
const MAX_ENTRIES: usize = 64;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct SavedSession {
    pub(crate) enabled: bool,
    pub(crate) active: Option<usize>,
    pub(crate) entries: Vec<(PathBuf, u16)>,
}

pub(crate) fn valid_path(path: &Path) -> bool {
    path.is_absolute()
        && path
            .to_str()
            .is_some_and(|s| s.len() <= 4096 && !s.chars().any(char::is_control))
        && path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|name| crate::document::validate(name, "").is_ok())
}

impl SavedSession {
    fn valid(&self) -> bool {
        if !self.enabled && !self.entries.is_empty() {
            return false;
        }
        if self.entries.len() > MAX_ENTRIES
            || (self.entries.is_empty() != self.active.is_none())
            || self.active.is_some_and(|index| index >= self.entries.len())
        {
            return false;
        }
        self.entries
            .iter()
            .enumerate()
            .all(|(index, (path, progress))| {
                *progress <= 1000
                    && valid_path(path)
                    && !self.entries[..index].iter().any(|(other, _)| other == path)
            })
    }

    fn encode(&self) -> String {
        let active = self
            .active
            .map_or_else(|| "none".into(), |index| index.to_string());
        let mut result = format!("version=1\nenabled={}\nactive={active}\n", self.enabled);
        for (path, progress) in &self.entries {
            result.push_str(&format!(
                "{progress}\t{}\n",
                path.to_str().expect("validated path")
            ));
        }
        result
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
        let active = match lines.next().and_then(|line| line.strip_prefix("active=")) {
            Some("none") => None,
            Some(value) => Some(
                value
                    .parse::<usize>()
                    .map_err(|_| SettingsError::InvalidFormat)?,
            ),
            None => return Err(SettingsError::InvalidFormat),
        };
        let mut entries = Vec::new();
        for line in lines {
            if entries.len() == MAX_ENTRIES {
                return Err(SettingsError::InvalidFormat);
            }
            let (progress, path) = line.split_once('\t').ok_or(SettingsError::InvalidFormat)?;
            let progress = progress
                .parse::<u16>()
                .map_err(|_| SettingsError::InvalidFormat)?;
            entries.push((PathBuf::from(path), progress));
        }
        let value = Self {
            enabled,
            active,
            entries,
        };
        if !value.valid() {
            return Err(SettingsError::InvalidFormat);
        }
        Ok(value)
    }
}

fn read_session(directory: &Path) -> Result<SavedSession, SettingsError> {
    match read_config_bounded(directory, FILE, MAX_BYTES)? {
        Some(bytes) => SavedSession::decode(&bytes),
        None => Ok(SavedSession::default()),
    }
}

impl SettingsStore {
    pub(crate) fn load_reading_session(&self) -> Result<SavedSession, SettingsError> {
        let _guard = self.access.lock().map_err(|_| SettingsError::Busy)?;
        read_session(
            self.directory
                .as_deref()
                .ok_or(SettingsError::Unavailable)?,
        )
    }

    // None policy: checkpoint only when the on-disk policy is already enabled.
    // Explicit policy change is the only way to enable/disable it.
    pub(crate) fn save_reading_session(
        &self,
        mut value: SavedSession,
        policy: Option<bool>,
    ) -> Result<(), SettingsError> {
        let _guard = self.access.lock().map_err(|_| SettingsError::Busy)?;
        let directory = self
            .directory
            .as_deref()
            .ok_or(SettingsError::Unavailable)?;
        let previous = read_session(directory)?;
        let enabled = policy.unwrap_or(previous.enabled);
        if !enabled {
            value = SavedSession::default();
        }
        value.enabled = enabled;
        if !value.valid() {
            return Err(SettingsError::InvalidFormat);
        }
        if previous == value {
            return Ok(());
        }
        let encoded = value.encode();
        if encoded.len() > MAX_BYTES {
            return Err(SettingsError::TooLarge);
        }
        fs::create_dir_all(directory)?;
        if !directory_present(directory)? {
            return Err(SettingsError::Unavailable);
        }
        let (temporary, mut file) = create_temporary(directory)?;
        let written = file
            .write_all(encoded.as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);
        let result = written
            .map_err(SettingsError::from)
            .and_then(|()| {
                read_session(directory).and_then(|current| {
                    if current == previous {
                        Ok(())
                    } else {
                        Err(SettingsError::Busy)
                    }
                })
            })
            .and_then(|()| {
                fs::rename(&temporary, directory.join(FILE)).map_err(SettingsError::from)
            });
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::TestDirectory;

    #[test]
    fn opt_in_round_trip_and_disable_clears_paths() {
        let dir = TestDirectory::new();
        let store = SettingsStore::new(Some(dir.0.clone()));
        let value = || SavedSession {
            enabled: true,
            active: Some(0),
            entries: vec![(dir.0.join("ação.md"), 725)],
        };
        assert_eq!(
            store.load_reading_session().unwrap(),
            SavedSession::default()
        );
        store.save_reading_session(value(), None).unwrap();
        assert!(!dir.0.join(FILE).exists());
        store.save_reading_session(value(), Some(true)).unwrap();
        assert_eq!(store.load_reading_session().unwrap(), value());
        store.save_reading_session(value(), Some(false)).unwrap();
        store.save_reading_session(value(), None).unwrap();
        assert_eq!(
            store.load_reading_session().unwrap(),
            SavedSession::default()
        );
        assert!(
            !fs::read_to_string(dir.0.join(FILE))
                .unwrap()
                .contains("ação.md")
        );
    }

    #[test]
    fn malformed_and_future_checkpoints_are_preserved() {
        let dir = TestDirectory::new();
        let store = SettingsStore::new(Some(dir.0.clone()));
        for bytes in [
            b"version=2\nenabled=true\nactive=none\n".as_slice(),
            b"version=1\nenabled=true\nactive=0\n1001\trelative.md\n",
        ] {
            fs::write(dir.0.join(FILE), bytes).unwrap();
            assert!(store.load_reading_session().is_err());
            assert!(
                store
                    .save_reading_session(SavedSession::default(), Some(false))
                    .is_err()
            );
            assert_eq!(fs::read(dir.0.join(FILE)).unwrap(), bytes);
        }
    }
}
