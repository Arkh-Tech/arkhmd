//! Shared metadata checks for native reads. Not a race-proof filesystem sandbox.
use std::{
    fs::{File, Metadata},
    io,
    path::Path,
};

pub(crate) fn is_link(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    metadata.file_type().is_symlink()
}

pub(crate) fn regular(metadata: &Metadata) -> bool {
    metadata.is_file() && !is_link(metadata)
}

fn same_file(before: &Metadata, after: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if before.dev() != after.dev()
            || before.ino() != after.ino()
            || before.ctime() != after.ctime()
            || before.ctime_nsec() != after.ctime_nsec()
        {
            return false;
        }
    }
    regular(after) && before.len() == after.len() && before.modified().ok() == after.modified().ok()
}

pub(crate) fn open_checked(path: &Path, before: &Metadata) -> io::Result<File> {
    let unsafe_path = || io::Error::new(io::ErrorKind::InvalidData, "file identity changed");
    if !regular(before) {
        return Err(unsafe_path());
    }
    let file = File::open(path)?;
    if !same_file(before, &file.metadata()?) || !same_file(before, &path.symlink_metadata()?) {
        return Err(unsafe_path());
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn rejects_changed_file_after_inspection() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("arkhmd-file-{}-{nonce}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("file.md");
        fs::write(&path, "a").unwrap();
        let before = path.symlink_metadata().unwrap();
        assert!(open_checked(&path, &before).is_ok());
        fs::write(&path, "changed").unwrap();
        assert!(open_checked(&path, &before).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
