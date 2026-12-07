//! Linux-only startup profiles. No WebView or global environment mutation.
use super::{SettingsError, SettingsStore, create_temporary, directory_present, read_config};
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const FILE: &str = "graphics.conf";
const APP_ID: &str = "br.com.arkhtech.arkhmd";
const DMABUF: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
const COMPOSITING: &str = "WEBKIT_DISABLE_COMPOSITING_MODE";
const OVERRIDE: &str = "ARKHMD_GRAPHICS_OVERRIDE";
const PREPARED: &str = "ARKHMD_GRAPHICS_PREPARED";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    System,
    Dmabuf,
    Compositing,
}

impl Mode {
    pub fn from_id(value: &str) -> Option<Self> {
        match value {
            "system" => Some(Self::System),
            "dmabuf" => Some(Self::Dmabuf),
            "compositing" => Some(Self::Compositing),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dmabuf => "dmabuf",
            Self::Compositing => "compositing",
        }
    }

    fn apply(self, command: &mut Command) {
        command.env_remove(DMABUF).env_remove(COMPOSITING);
        match self {
            Self::System => {}
            Self::Dmabuf => {
                command.env(DMABUF, "1");
            }
            Self::Compositing => {
                command.env(COMPOSITING, "1");
            }
        }
    }
}

fn config_directory() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::home_dir()
                .filter(|path| path.is_absolute())
                .map(|path| path.join(".config"))
        })
        .map(|path| path.join(APP_ID))
}

fn decode(bytes: &[u8]) -> Result<Mode, SettingsError> {
    let text = std::str::from_utf8(bytes).map_err(|_| SettingsError::InvalidFormat)?;
    let mut lines = text.lines();
    match lines.next() {
        Some("version=1") => {}
        Some(line) if line.starts_with("version=") => {
            return Err(SettingsError::UnsupportedVersion);
        }
        _ => return Err(SettingsError::InvalidFormat),
    }
    let mode = lines
        .next()
        .and_then(|line| line.strip_prefix("mode="))
        .and_then(Mode::from_id)
        .ok_or(SettingsError::InvalidFormat)?;
    if lines.next().is_some() {
        return Err(SettingsError::InvalidFormat);
    }
    Ok(mode)
}

fn read_profile(directory: &Path) -> Result<Option<Mode>, SettingsError> {
    read_config(directory, FILE)?
        .as_deref()
        .map(decode)
        .transpose()
}

impl SettingsStore {
    fn graphics_directory(&self) -> Result<&Path, SettingsError> {
        let directory = self
            .directory
            .as_deref()
            .ok_or(SettingsError::Unavailable)?;
        // Refuse to save a preference that the pre-Tauri startup cannot find.
        if config_directory().as_deref() != Some(directory) {
            return Err(SettingsError::Unavailable);
        }
        Ok(directory)
    }

    pub fn load_graphics(&self) -> Result<Option<Mode>, SettingsError> {
        let _guard = self.access.lock().map_err(|_| SettingsError::Busy)?;
        read_profile(self.graphics_directory()?)
    }

    pub fn save_graphics(&self, mode: Mode) -> Result<(), SettingsError> {
        let _guard = self.access.lock().map_err(|_| SettingsError::Busy)?;
        write_profile(self.graphics_directory()?, mode)
    }
}

fn write_profile(directory: &Path, mode: Mode) -> Result<(), SettingsError> {
    read_profile(directory)?;
    fs::create_dir_all(directory)?;
    if !directory_present(directory)? {
        return Err(SettingsError::Unavailable);
    }
    let (temporary, mut file) = create_temporary(directory)?;
    let result = file
        .write_all(format!("version=1\nmode={}\n", mode.as_str()).as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);
    let result = result
        .map_err(SettingsError::from)
        .and_then(|()| read_profile(directory).map(|_| ()))
        .and_then(|()| fs::rename(&temporary, directory.join(FILE)).map_err(SettingsError::from));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn classify(dmabuf: Option<&OsStr>, compositing: Option<&OsStr>) -> &'static str {
    match (dmabuf, compositing) {
        (None, None) => "system",
        (Some(value), None) if value == "1" => "dmabuf",
        (None, Some(value)) if value == "1" => "compositing",
        _ => "custom",
    }
}

pub fn active_mode() -> &'static str {
    classify(
        env::var_os(DMABUF).as_deref(),
        env::var_os(COMPOSITING).as_deref(),
    )
}

pub fn override_mode() -> Option<Mode> {
    env::var(OVERRIDE).ok().as_deref().and_then(Mode::from_id)
}

/// Run before Tauri and GTK. Missing/invalid profile preserves the launcher's environment.
/// Only re-exec the same executable if the finite desired environment differs.
pub fn prepare() {
    let pid = std::process::id().to_string();
    // An exec retains its PID. Bound the operation even if another process edits the file.
    if env::var(PREPARED).ok().as_deref() == Some(pid.as_str()) {
        return;
    }
    let mode = override_mode().or_else(|| {
        let directory = config_directory()?;
        match read_profile(&directory) {
            Ok(mode) => mode,
            Err(error) => {
                eprintln!("ArkhMD: graphics preference unavailable: {error:?}");
                None
            }
        }
    });
    let Some(mode) = mode else { return };
    if active_mode() == mode.as_str() {
        return;
    }
    // Use the running executable's absolute path (no PATH lookup or IPC input).
    // Preserve its basename for native desktop integration.
    let executable = match env::current_exe() {
        Ok(path) if path.is_absolute() => path,
        _ => {
            eprintln!("ArkhMD: graphics startup executable unavailable");
            return;
        }
    };
    let mut command = Command::new(executable);
    let mut args = env::args_os();
    if let Some(original) = args.next() {
        command.arg0(original);
    }
    command.args(args).env(PREPARED, pid);
    mode.apply(&mut command);
    let error = command.exec();
    eprintln!(
        "ArkhMD: graphics startup override failed: {:?}",
        error.kind()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::tests::TestDirectory;

    #[test]
    fn finite_profiles_and_environment() {
        for mode in [Mode::System, Mode::Dmabuf, Mode::Compositing] {
            assert_eq!(
                decode(format!("version=1\r\nmode={}\r\n", mode.as_str()).as_bytes()),
                Ok(mode)
            );
            let mut command = Command::new("unused");
            mode.apply(&mut command);
            let changes: std::collections::HashMap<_, _> = command.get_envs().collect();
            assert_eq!(
                changes[OsStr::new(DMABUF)],
                (mode == Mode::Dmabuf).then_some(OsStr::new("1"))
            );
            assert_eq!(
                changes[OsStr::new(COMPOSITING)],
                (mode == Mode::Compositing).then_some(OsStr::new("1"))
            );
        }
        assert_eq!(classify(None, None), "system");
        assert_eq!(classify(Some(OsStr::new("1")), None), "dmabuf");
        assert_eq!(classify(None, Some(OsStr::new("1"))), "compositing");
        assert_eq!(
            classify(Some(OsStr::new("1")), Some(OsStr::new("1"))),
            "custom"
        );
        for bytes in [
            b"version=2\nmode=system\n".as_slice(),
            b"version=1\nmode=unknown\n",
            b"version=1\nmode=system\nextra=1\n",
        ] {
            assert!(decode(bytes).is_err());
        }
    }

    #[test]
    fn startup_reexec_child() {
        let Ok(expected) = env::var("ARKHMD_TEST_GRAPHICS_CHILD") else {
            return;
        };
        let pid = std::process::id();
        prepare();
        assert_eq!(active_mode(), expected);
        assert_eq!(env::var(PREPARED).unwrap(), pid.to_string());
        assert_eq!(
            env::current_dir().unwrap(),
            PathBuf::from(env::var_os("XDG_CONFIG_HOME").unwrap())
        );
        assert_eq!(
            env::args().skip(1).collect::<Vec<_>>(),
            [
                "--exact",
                "settings::graphics::tests::startup_reexec_child",
                "--nocapture"
            ]
        );
        println!("ArkhMD graphics child: {expected} {pid}");
    }

    #[test]
    fn startup_reexec_uses_saved_profile_and_recovery_override() {
        let directory = TestDirectory::new();
        write_profile(&directory.0.join(APP_ID), Mode::Dmabuf).unwrap();
        let executable = env::current_exe().unwrap();
        for (recovery, expected) in [
            (None, "dmabuf"),
            (Some("system"), "system"),
            (Some("compositing"), "compositing"),
        ] {
            let mut command = Command::new(&executable);
            command
                .args([
                    "--exact",
                    "settings::graphics::tests::startup_reexec_child",
                    "--nocapture",
                ])
                .current_dir(&directory.0)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .env("XDG_CONFIG_HOME", &directory.0)
                .env("ARKHMD_TEST_GRAPHICS_CHILD", expected)
                .env(DMABUF, "original-d")
                .env(COMPOSITING, "original-c")
                .env_remove(PREPARED)
                .env_remove(OVERRIDE);
            if let Some(recovery) = recovery {
                command.env(OVERRIDE, recovery);
            }
            let child = command.spawn().unwrap();
            let pid = child.id();
            let output = child.wait_with_output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                String::from_utf8_lossy(&output.stdout)
                    .contains(&format!("ArkhMD graphics child: {expected} {pid}"))
            );
        }
        assert_eq!(
            read_profile(&directory.0.join(APP_ID)),
            Ok(Some(Mode::Dmabuf))
        );
    }

    #[test]
    fn explicit_profile_preserves_theme_and_invalid_files() {
        let directory = TestDirectory::new();
        let settings = directory.0.join("settings.conf");
        fs::write(&settings, b"version=1\ntheme=charm-dark\nzoom=130\n").unwrap();
        assert_eq!(read_profile(&directory.0), Ok(None));
        write_profile(&directory.0, Mode::Dmabuf).unwrap();
        assert_eq!(read_profile(&directory.0), Ok(Some(Mode::Dmabuf)));
        write_profile(&directory.0, Mode::System).unwrap();
        assert_eq!(read_profile(&directory.0), Ok(Some(Mode::System)));
        assert_eq!(
            fs::read(settings).unwrap(),
            b"version=1\ntheme=charm-dark\nzoom=130\n"
        );
        let path = directory.0.join(FILE);
        fs::write(&path, b"version=2\nmode=system\n").unwrap();
        assert_eq!(
            write_profile(&directory.0, Mode::Dmabuf),
            Err(SettingsError::UnsupportedVersion)
        );
        assert_eq!(fs::read(&path).unwrap(), b"version=2\nmode=system\n");
        fs::write(&path, vec![b'x'; 4097]).unwrap();
        assert_eq!(read_profile(&directory.0), Err(SettingsError::TooLarge));
        fs::remove_file(&path).unwrap();
        let other = directory.0.join("other");
        fs::write(&other, b"untouched").unwrap();
        std::os::unix::fs::symlink(&other, &path).unwrap();
        assert_eq!(
            write_profile(&directory.0, Mode::System),
            Err(SettingsError::UnsafePath)
        );
        assert_eq!(fs::read(other).unwrap(), b"untouched");
    }
}
