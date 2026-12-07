//! Versioned local preferences. Rust-only until the settings UI is authorized.
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(target_os = "linux")]
pub mod graphics;

pub(crate) mod reading_session;
pub(crate) mod recent;
mod reload;

const FILE_NAME: &str = "settings.conf";
const MAX_BYTES: usize = 4096;
const VERSION: &str = "version=1";
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Theme {
    #[default]
    ArkhDark,
    ArkhLight,
    CharmDark,
    CharmLight,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ArkhDark => "arkh-dark",
            Self::ArkhLight => "arkh-light",
            Self::CharmDark => "charm-dark",
            Self::CharmLight => "charm-light",
        }
    }

    pub fn from_id(value: &str) -> Option<Self> {
        match value {
            "arkh-dark" => Some(Self::ArkhDark),
            "arkh-light" => Some(Self::ArkhLight),
            "charm-dark" => Some(Self::CharmDark),
            "charm-light" => Some(Self::CharmLight),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Settings {
    theme: Theme,
    zoom: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            zoom: 100,
        }
    }
}

impl Settings {
    pub fn new(theme: Theme, zoom: u16) -> Result<Self, SettingsError> {
        if !matches!(zoom, 80 | 90 | 100 | 110 | 120 | 130 | 140 | 150 | 160) {
            return Err(SettingsError::InvalidFormat);
        }
        Ok(Self { theme, zoom })
    }

    pub fn theme(self) -> Theme {
        self.theme
    }

    pub fn zoom(self) -> u16 {
        self.zoom
    }

    fn encode(self) -> String {
        format!(
            "{VERSION}\ntheme={}\nzoom={}\n",
            self.theme.as_str(),
            self.zoom
        )
    }

    fn decode(bytes: &[u8]) -> Result<Self, SettingsError> {
        if bytes.len() > MAX_BYTES {
            return Err(SettingsError::TooLarge);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| SettingsError::InvalidFormat)?;
        let mut lines = text.lines();
        match lines.next() {
            Some(VERSION) => {}
            Some(line) if line.starts_with("version=") => {
                return Err(SettingsError::UnsupportedVersion);
            }
            _ => return Err(SettingsError::InvalidFormat),
        }
        let theme = lines
            .next()
            .and_then(|line| line.strip_prefix("theme="))
            .and_then(Theme::from_id)
            .ok_or(SettingsError::InvalidFormat)?;
        let raw_zoom = lines
            .next()
            .and_then(|line| line.strip_prefix("zoom="))
            .ok_or(SettingsError::InvalidFormat)?;
        let zoom: u16 = raw_zoom.parse().map_err(|_| SettingsError::InvalidFormat)?;
        if lines.next().is_some() || raw_zoom != zoom.to_string() {
            return Err(SettingsError::InvalidFormat);
        }
        Self::new(theme, zoom)
    }
}

/// No paths or file contents in error values/logs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettingsError {
    Unavailable,
    UnsupportedVersion,
    InvalidFormat,
    TooLarge,
    UnsafePath,
    Busy,
    Io(io::ErrorKind),
}

impl From<io::Error> for SettingsError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
}

/// Single application-owned store. Callers must supply Tauri's app_config_dir,
/// never a path from the reader. The lock serializes calls to this instance.
pub struct SettingsStore {
    directory: Option<PathBuf>,
    access: Mutex<()>,
}

impl SettingsStore {
    pub fn new(directory: Option<PathBuf>) -> Self {
        Self {
            directory: directory.filter(|path| path.is_absolute()),
            access: Mutex::new(()),
        }
    }

    /// Missing file is normal; other failures remain distinguishable.
    /// This does not create files or directories.
    pub fn load(&self) -> Result<Settings, SettingsError> {
        let _guard = self.access.lock().map_err(|_| SettingsError::Busy)?;
        let directory = self
            .directory
            .as_deref()
            .ok_or(SettingsError::Unavailable)?;
        read_settings(directory)
    }

    /// Explicit write only. Refuse to overwrite malformed/newer configurations.
    /// Write a fresh temporary file in the same directory and replace by rename.
    pub fn save(&self, settings: Settings) -> Result<(), SettingsError> {
        let _guard = self.access.lock().map_err(|_| SettingsError::Busy)?;
        let directory = self
            .directory
            .as_deref()
            .ok_or(SettingsError::Unavailable)?;
        read_settings(directory)?;
        fs::create_dir_all(directory)?;
        if !directory_present(directory)? {
            return Err(SettingsError::Unavailable);
        }
        let (temporary, mut file) = create_temporary(directory)?;
        let written = file
            .write_all(settings.encode().as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);
        let result = written
            .map_err(SettingsError::from)
            .and_then(|()| read_settings(directory).map(|_| ()))
            .and_then(|()| {
                fs::rename(&temporary, directory.join(FILE_NAME)).map_err(SettingsError::from)
            });
        if result.is_err() {
            // Only remove the temporary file created by this operation.
            let _ = fs::remove_file(&temporary);
        }
        result
    }
}

fn directory_present(directory: &Path) -> Result<bool, SettingsError> {
    match directory.symlink_metadata() {
        Ok(metadata) if metadata.is_dir() && !crate::file_guard::is_link(&metadata) => Ok(true),
        Ok(_) => Err(SettingsError::UnsafePath),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

fn read_settings(directory: &Path) -> Result<Settings, SettingsError> {
    match read_config(directory, FILE_NAME)? {
        Some(bytes) => Settings::decode(&bytes),
        None => Ok(Settings::default()),
    }
}

fn read_config(directory: &Path, name: &str) -> Result<Option<Vec<u8>>, SettingsError> {
    read_config_bounded(directory, name, MAX_BYTES)
}

fn read_config_bounded(
    directory: &Path,
    name: &str,
    limit: usize,
) -> Result<Option<Vec<u8>>, SettingsError> {
    if !directory_present(directory)? {
        return Ok(None);
    }
    let path = directory.join(name);
    let metadata = match path.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !crate::file_guard::regular(&metadata) {
        return Err(SettingsError::UnsafePath);
    }
    if metadata.len() > limit as u64 {
        return Err(SettingsError::TooLarge);
    }
    let file = crate::file_guard::open_checked(&path, &metadata).map_err(|error| {
        if error.kind() == io::ErrorKind::InvalidData {
            SettingsError::UnsafePath
        } else {
            error.into()
        }
    })?;
    let mut bytes = Vec::new();
    // Bound the actual read even if the file grows after checking metadata.
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(SettingsError::TooLarge);
    }
    Ok(Some(bytes))
}

fn create_temporary(directory: &Path) -> Result<(PathBuf, File), SettingsError> {
    for _ in 0..32 {
        let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!(".settings-{}-{sequence}.tmp", std::process::id()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.into()),
        }
    }
    Err(SettingsError::Busy)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) struct TestDirectory(pub(super) PathBuf);

    impl TestDirectory {
        pub(super) fn new() -> Self {
            for _ in 0..32 {
                let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
                let path = std::env::temp_dir().join(format!(
                    "arkhmd-settings-test-{}-{sequence}",
                    std::process::id()
                ));
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("cannot create test directory: {error}"),
                }
            }
            panic!("cannot reserve test directory");
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn defaults_and_all_valid_preferences_round_trip() {
        assert_eq!(Settings::default().theme(), Theme::ArkhDark);
        assert_eq!(Settings::default().zoom(), 100);
        for theme in [
            Theme::ArkhDark,
            Theme::ArkhLight,
            Theme::CharmDark,
            Theme::CharmLight,
        ] {
            for zoom in (80..=160).step_by(10) {
                let settings = Settings::new(theme, zoom).unwrap();
                assert_eq!(Settings::decode(settings.encode().as_bytes()), Ok(settings));
            }
        }
        assert_eq!(
            Settings::decode(b"version=1\r\ntheme=arkh-dark\r\nzoom=100\r\n"),
            Ok(Settings::default())
        );
    }

    #[test]
    fn malformed_or_future_schema_is_rejected() {
        for bytes in [
            &b""[..],
            b"version=1\ntheme=unknown\nzoom=100\n",
            b"version=1\ntheme=arkh-dark\nzoom=85\n",
            b"version=1\ntheme=arkh-dark\nzoom=170\n",
            b"version=1\ntheme=arkh-dark\nzoom=+100\n",
            b"version=1\ntheme=arkh-dark\nzoom=100\nzoom=100\n",
            b"version=1\ntheme=arkh-dark\n",
            b"version=1\ntheme=arkh-dark\nzoom=100\npath=/tmp\n",
            b"\xff",
        ] {
            assert_eq!(Settings::decode(bytes), Err(SettingsError::InvalidFormat));
        }
        assert_eq!(
            Settings::decode(b"version=2\n"),
            Err(SettingsError::UnsupportedVersion)
        );
        assert_eq!(
            Settings::decode(&vec![b'x'; MAX_BYTES + 1]),
            Err(SettingsError::TooLarge)
        );
    }

    #[test]
    fn first_load_is_read_only_and_save_replaces_valid_file() {
        let root = TestDirectory::new();
        let directory = root.0.join("preferences");
        let store = SettingsStore::new(Some(directory.clone()));
        assert_eq!(store.load(), Ok(Settings::default()));
        assert!(!directory.exists());
        let first = Settings::new(Theme::CharmLight, 140).unwrap();
        store.save(first).unwrap();
        assert_eq!(
            SettingsStore::new(Some(directory.clone())).load(),
            Ok(first)
        );
        let second = Settings::new(Theme::ArkhLight, 80).unwrap();
        store.save(second).unwrap();
        assert_eq!(store.load(), Ok(second));
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        assert_eq!(
            fs::read_to_string(directory.join(FILE_NAME)).unwrap(),
            second.encode()
        );
    }

    #[test]
    fn invalid_or_oversized_file_is_never_overwritten() {
        let root = TestDirectory::new();
        let path = root.0.join(FILE_NAME);
        let store = SettingsStore::new(Some(root.0.clone()));
        for (bytes, error) in [
            (b"version=2\n".to_vec(), SettingsError::UnsupportedVersion),
            (b"broken".to_vec(), SettingsError::InvalidFormat),
            (vec![b'x'; MAX_BYTES + 1], SettingsError::TooLarge),
        ] {
            fs::write(&path, &bytes).unwrap();
            assert_eq!(store.load(), Err(error));
            assert_eq!(store.save(Settings::default()), Err(error));
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
        assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
    }

    #[test]
    fn unavailable_and_non_regular_paths_are_rejected() {
        let root = TestDirectory::new();
        let unavailable = SettingsStore::new(None);
        assert_eq!(unavailable.load(), Err(SettingsError::Unavailable));
        assert_eq!(
            unavailable.save(Settings::default()),
            Err(SettingsError::Unavailable)
        );
        let relative = SettingsStore::new(Some(PathBuf::from("relative")));
        assert_eq!(relative.load(), Err(SettingsError::Unavailable));
        fs::create_dir(root.0.join(FILE_NAME)).unwrap();
        let store = SettingsStore::new(Some(root.0.clone()));
        assert_eq!(store.load(), Err(SettingsError::UnsafePath));
        assert_eq!(
            store.save(Settings::default()),
            Err(SettingsError::UnsafePath)
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_and_unowned_temporary_files_are_not_modified() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let root = TestDirectory::new();
        let directory = root.0.join("real");
        fs::create_dir(&directory).unwrap();
        let alias = root.0.join("alias");
        symlink(&directory, &alias).unwrap();
        let alias_store = SettingsStore::new(Some(alias));
        assert_eq!(
            alias_store.save(Settings::default()),
            Err(SettingsError::UnsafePath)
        );
        let other = root.0.join("other.conf");
        fs::write(&other, b"untouched").unwrap();
        let path = directory.join(FILE_NAME);
        symlink(&other, &path).unwrap();
        let store = SettingsStore::new(Some(directory.clone()));
        assert_eq!(store.load(), Err(SettingsError::UnsafePath));
        assert_eq!(
            store.save(Settings::default()),
            Err(SettingsError::UnsafePath)
        );
        assert_eq!(fs::read(&other).unwrap(), b"untouched");
        fs::remove_file(&path).unwrap();
        let leftover = directory.join(".settings-unowned.tmp");
        fs::write(&leftover, b"leave me alone").unwrap();
        store.save(Settings::default()).unwrap();
        assert_eq!(fs::read(&leftover).unwrap(), b"leave me alone");
        assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o077, 0);
    }
}
