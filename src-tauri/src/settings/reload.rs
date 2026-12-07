//! Opt-in automatic reload policy, separate from appearance and history.
use super::{SettingsError, SettingsStore, create_temporary, directory_present, read_config};
use std::{fs, io::Write, path::Path};

const FILE: &str = "reload.conf";

fn decode(bytes: &[u8]) -> Result<bool, SettingsError> {
    let text = std::str::from_utf8(bytes).map_err(|_| SettingsError::InvalidFormat)?;
    let mut lines = text.lines();
    match lines.next() {
        Some("version=1") => {}
        Some(line) if line.starts_with("version=") => {
            return Err(SettingsError::UnsupportedVersion);
        }
        _ => return Err(SettingsError::InvalidFormat),
    }
    match (lines.next(), lines.next()) {
        (Some("automatic=true"), None) => Ok(true),
        (Some("automatic=false"), None) => Ok(false),
        _ => Err(SettingsError::InvalidFormat),
    }
}

fn read_policy(directory: &Path) -> Result<bool, SettingsError> {
    match read_config(directory, FILE)? {
        Some(bytes) => decode(&bytes),
        None => Ok(false),
    }
}

impl SettingsStore {
    pub(crate) fn load_auto_reload(&self) -> Result<bool, SettingsError> {
        let _guard = self.access.lock().map_err(|_| SettingsError::Busy)?;
        read_policy(
            self.directory
                .as_deref()
                .ok_or(SettingsError::Unavailable)?,
        )
    }

    pub(crate) fn save_auto_reload(&self, automatic: bool) -> Result<(), SettingsError> {
        let _guard = self.access.lock().map_err(|_| SettingsError::Busy)?;
        let directory = self
            .directory
            .as_deref()
            .ok_or(SettingsError::Unavailable)?;
        read_policy(directory)?;
        fs::create_dir_all(directory)?;
        if !directory_present(directory)? {
            return Err(SettingsError::Unavailable);
        }
        let (temporary, mut file) = create_temporary(directory)?;
        let written = file
            .write_all(format!("version=1\nautomatic={automatic}\n").as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);
        let result = written
            .map_err(SettingsError::from)
            .and_then(|()| read_policy(directory).map(|_| ()))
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
    fn defaults_to_manual_and_persists_explicit_choice() {
        let directory = TestDirectory::new();
        let store = SettingsStore::new(Some(directory.0.clone()));
        assert_eq!(store.load_auto_reload(), Ok(false));
        assert!(!directory.0.join(FILE).exists());
        store.save_auto_reload(true).unwrap();
        let reopened = SettingsStore::new(Some(directory.0.clone()));
        assert_eq!(reopened.load_auto_reload(), Ok(true));
        reopened.save_auto_reload(false).unwrap();
        assert_eq!(store.load_auto_reload(), Ok(false));
        assert!(!directory.0.join("settings.conf").exists());
    }

    #[test]
    fn invalid_or_future_policy_is_not_overwritten() {
        let directory = TestDirectory::new();
        let path = directory.0.join(FILE);
        let store = SettingsStore::new(Some(directory.0.clone()));
        for bytes in [
            b"version=2\nautomatic=true\n".as_slice(),
            b"version=1\nautomatic=yes\n",
            b"version=1\nautomatic=true\nextra=1\n",
        ] {
            fs::write(&path, bytes).unwrap();
            assert!(store.load_auto_reload().is_err());
            assert!(store.save_auto_reload(true).is_err());
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
    }
}
