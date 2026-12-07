//! Best-effort metadata fingerprint; no document contents are read by polling.
use std::{path::Path, time::SystemTime};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileStamp {
    len: u64,
    modified: Option<SystemTime>,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
}

impl FileStamp {
    pub(crate) fn read(path: &Path) -> Result<Self, String> {
        let metadata = path
            .symlink_metadata()
            .map_err(|_| "Não foi possível verificar o arquivo.")?;
        if !crate::file_guard::regular(&metadata)
            || metadata.len() > crate::document::MAX_DOCUMENT_BYTES as u64
        {
            return Err("Arquivo indisponível ou fora dos limites do leitor.".into());
        }
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        Ok(Self {
            len: metadata.len(),
            modified: metadata.modified().ok(),
            #[cfg(unix)]
            identity: (
                metadata.dev(),
                metadata.ino(),
                metadata.ctime(),
                metadata.ctime_nsec(),
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::FileStamp;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn detects_length_change_and_missing_file() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("arkhmd-stamp-{}-{nonce}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("test.md");
        fs::write(&path, "A").unwrap();
        let first = FileStamp::read(&path).unwrap();
        assert_eq!(first, FileStamp::read(&path).unwrap());
        fs::write(&path, "AB").unwrap();
        assert_ne!(first, FileStamp::read(&path).unwrap());
        fs::remove_file(&path).unwrap();
        assert!(FileStamp::read(&path).is_err());
        fs::remove_dir(directory).unwrap();
    }
}
