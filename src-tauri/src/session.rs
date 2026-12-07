//! In-memory native documents. Paths remain in Rust; each snapshot owns its
//! sanitized HTML and external-link catalog. No filesystem access from IPC.
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use crate::{drop_file::OpenedDocument, file_stamp::FileStamp};

// Provisional safety ceilings for this increment, not measured memory usage.
const MAX_OPEN_DOCUMENTS: usize = 64;
const MAX_SESSION_BYTES: usize = 64 * 1024 * 1024;

struct Entry {
    id: u32,
    path: PathBuf,
    document: OpenedDocument,
    stamp: Option<FileStamp>,
    progress: u16,
}

pub(crate) struct Documents {
    entries: Vec<Entry>,
    bytes: usize,
    max_entries: usize,
    max_bytes: usize,
    // Last accepted selection, not an acknowledgement of WebView presentation.
    active: Option<usize>,
    next_id: u32,
    initialized: bool,
    preserve_checkpoint: bool,
}

#[derive(Default)]
pub(crate) struct Session(pub(crate) Mutex<Documents>);

fn payload_bytes(path: &Path, (name, (html, urls)): &OpenedDocument) -> usize {
    path.as_os_str().as_encoded_bytes().len()
        + name.len()
        + html.len()
        + urls.iter().map(String::len).sum::<usize>()
}

impl Default for Documents {
    fn default() -> Self {
        Self::new(MAX_OPEN_DOCUMENTS, MAX_SESSION_BYTES)
    }
}

// Only opaque IDs, display names and the active sanitized snapshot cross IPC.
pub(crate) type Snapshot = (Vec<(u32, String)>, Option<u32>, OpenedDocument);

impl Documents {
    fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            entries: Vec::new(),
            bytes: 0,
            max_entries,
            max_bytes,
            active: None,
            next_id: 1,
            initialized: false,
            preserve_checkpoint: false,
        }
    }

    // Selection only changes the active index. Copy the active payload once,
    // at the actual IPC snapshot boundary, not during native opening.
    pub(crate) fn select(&mut self, path: &Path) -> bool {
        if let Some(index) = self
            .entries
            .iter()
            .position(|entry| entry.path.as_path() == path)
        {
            self.active = Some(index);
            true
        } else {
            false
        }
    }

    pub(crate) fn snapshot(&self) -> Snapshot {
        let entries = self
            .entries
            .iter()
            .map(|entry| (entry.id, entry.document.0.clone()))
            .collect();
        let active = self.active.and_then(|index| self.entries.get(index));
        let document = active
            .map(|entry| entry.document.clone())
            .unwrap_or_else(|| {
                (
                    "welcome.md".into(),
                    crate::renderer::render(include_str!("../examples/welcome.md")),
                )
            });
        (entries, active.map(|entry| entry.id), document)
    }

    pub(crate) fn select_id(&mut self, id: u32) -> Result<(), String> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.id == id)
            .ok_or("Documento não está mais aberto.")?;
        self.active = Some(index);
        Ok(())
    }

    pub(crate) fn close_id(&mut self, id: u32) -> Result<(), String> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.id == id)
            .ok_or("Documento não está mais aberto.")?;
        let removed = self.entries.remove(index);
        self.bytes -= payload_bytes(&removed.path, &removed.document);
        self.active = match self.active {
            _ if self.entries.is_empty() => None,
            Some(active) if active == index => Some(index.min(self.entries.len() - 1)),
            Some(active) if active > index => Some(active - 1),
            active => active,
        };
        Ok(())
    }

    fn active_index(&self, id: u32) -> Result<usize, String> {
        self.active
            .filter(|&index| self.entries.get(index).is_some_and(|entry| entry.id == id))
            .ok_or_else(|| "Documento não está mais ativo.".into())
    }

    pub(crate) fn active_file(&self, id: u32) -> Result<(PathBuf, Option<FileStamp>), String> {
        let entry = &self.entries[self.active_index(id)?];
        Ok((entry.path.clone(), entry.stamp.clone()))
    }

    pub(crate) fn replace_active(
        &mut self,
        id: u32,
        document: OpenedDocument,
        stamp: Option<FileStamp>,
    ) -> Result<(), String> {
        let index = self.active_index(id)?;
        let entry = &mut self.entries[index];
        let remaining = self.bytes - payload_bytes(&entry.path, &entry.document);
        let bytes = payload_bytes(&entry.path, &document);
        if bytes > self.max_bytes - remaining {
            return Err(
                "Limite de conteúdo da sessão atingido. Documento anterior preservado.".into(),
            );
        }
        entry.document = document;
        entry.stamp = stamp;
        self.bytes = remaining + bytes;
        Ok(())
    }

    pub(crate) fn finish_startup(&mut self, failed: bool) {
        if !self.initialized {
            self.preserve_checkpoint = failed && self.entries.is_empty();
            self.initialized = true;
        }
    }

    pub(crate) fn preserves_checkpoint(&self) -> bool {
        self.preserve_checkpoint
    }

    pub(crate) fn allow_checkpoint(&mut self) {
        self.preserve_checkpoint = false;
    }

    pub(crate) fn is_initialized(&self) -> bool {
        self.initialized
    }

    pub(crate) fn positions(&self) -> Vec<(u32, u16)> {
        self.entries
            .iter()
            .map(|entry| (entry.id, entry.progress))
            .collect()
    }

    // Validate the complete ordered list before updating any entry. A stale
    // frontend snapshot cannot resurrect a closed path or modify a different ID.
    pub(crate) fn update_positions(&mut self, positions: &[(u32, u16)]) -> Result<(), String> {
        if positions.len() != self.entries.len()
            || positions
                .iter()
                .zip(&self.entries)
                .any(|((id, progress), entry)| *id != entry.id || *progress > 1000)
        {
            return Err("A sessão mudou ou a posição é inválida.".into());
        }
        for ((_, progress), entry) in positions.iter().zip(&mut self.entries) {
            entry.progress = *progress;
        }
        Ok(())
    }

    pub(crate) fn restore_progress(&mut self, progress: u16) -> Option<u32> {
        let entry = self.active.and_then(|index| self.entries.get_mut(index))?;
        entry.progress = progress.min(1000);
        Some(entry.id)
    }

    pub(crate) fn saved_session(&self) -> crate::settings::reading_session::SavedSession {
        use crate::settings::reading_session::{SavedSession, valid_path};
        let mut result = SavedSession {
            enabled: true,
            ..SavedSession::default()
        };
        for (index, entry) in self.entries.iter().enumerate() {
            if !valid_path(&entry.path) {
                continue;
            }
            if self.active == Some(index) {
                result.active = Some(result.entries.len());
            }
            result.entries.push((entry.path.clone(), entry.progress));
        }
        if result.active.is_none() {
            result.active = result.entries.len().checked_sub(1);
        }
        result
    }

    pub(crate) fn check_room(&self) -> Result<(), String> {
        if self.entries.len() >= self.max_entries || self.bytes >= self.max_bytes {
            return Err(
                "Limite temporário da sessão atingido. Feche documentos para liberar espaço."
                    .into(),
            );
        }
        Ok(())
    }

    pub(crate) fn insert(
        &mut self,
        path: PathBuf,
        document: OpenedDocument,
        stamp: Option<FileStamp>,
    ) -> Result<(), String> {
        if self.select(&path) {
            return Ok(());
        }
        self.check_room()?;
        let bytes = payload_bytes(&path, &document);
        if bytes > self.max_bytes - self.bytes {
            return Err(
                "Limite temporário de conteúdo da sessão atingido. Feche documentos para liberar espaço."
                    .into(),
            );
        }
        let index = self.entries.len();
        let id = self.next_id;
        self.next_id = id
            .checked_add(1)
            .ok_or("Limite de identificadores da sessão.")?;
        self.entries.push(Entry {
            id,
            path,
            document,
            stamp,
            progress: 0,
        });
        self.bytes += bytes;
        self.allow_checkpoint();
        self.active = Some(index);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Documents, MAX_OPEN_DOCUMENTS, payload_bytes};
    use std::path::Path;

    fn doc(name: &str, text: &str, url: &str) -> super::OpenedDocument {
        (name.into(), (text.into(), vec![url.into()]))
    }

    #[test]
    fn selection_retains_order_and_each_document_catalog() {
        let mut session = Documents::default();
        let a = doc("README.md", "<p>A</p>", "https://a.example/");
        let b = doc("README.md", "<p>B</p>", "https://b.example/");
        session
            .insert("a/README.md".into(), a.clone(), None)
            .unwrap();
        assert_eq!(session.snapshot().2, a);
        session
            .insert("b/README.md".into(), b.clone(), None)
            .unwrap();
        assert_eq!(session.snapshot().2, b);
        assert_eq!(session.active, Some(1));
        assert!(session.select(Path::new("a/README.md")));
        assert_eq!(session.snapshot().2, a);
        assert_eq!(session.active, Some(0));
        assert_eq!(session.entries.len(), 2);
        assert!(!session.select(Path::new("missing.md")));
        assert_eq!(session.active, Some(0));
        session
            .insert("a/README.md".into(), b.clone(), None)
            .unwrap();
        assert_eq!(session.snapshot().2, a);
        assert_eq!(session.entries.len(), 2);
        assert!(session.select(Path::new("b/README.md")));
        assert_eq!(session.snapshot().2, b);
    }

    #[test]
    fn count_limit_preserves_existing_selection_and_allows_reselection() {
        let mut session = Documents::default();
        for n in 0..MAX_OPEN_DOCUMENTS {
            session
                .insert(format!("{n}.md").into(), doc("x.md", "x", ""), None)
                .unwrap();
        }
        let bytes = session.bytes;
        assert!(
            session
                .insert("extra.md".into(), doc("x.md", "x", ""), None)
                .is_err()
        );
        assert_eq!(session.active, Some(MAX_OPEN_DOCUMENTS - 1));
        assert_eq!(session.bytes, bytes);
        assert!(session.select(Path::new("0.md")));
        assert_eq!(session.active, Some(0));
    }

    #[test]
    fn close_releases_budget_and_preserves_selection() {
        let mut session = Documents::default();
        for n in 1..=3 {
            session
                .insert(format!("{n}.md").into(), doc("same.md", "x", ""), None)
                .unwrap();
        }
        session.select_id(2).unwrap();
        let bytes = session.bytes;
        session.close_id(1).unwrap();
        assert!(session.bytes < bytes);
        assert_eq!(session.snapshot().1, Some(2));
        session.close_id(2).unwrap();
        assert_eq!(session.snapshot().1, Some(3));
        session.close_id(3).unwrap();
        assert_eq!(session.snapshot().1, None);
        assert_eq!(session.bytes, 0);
        assert!(session.select_id(2).is_err());
        assert!(session.close_id(2).is_err());
        session
            .insert("2.md".into(), doc("same.md", "new", ""), None)
            .unwrap();
        assert_eq!(session.snapshot().1, Some(4));
    }

    #[test]
    fn closing_last_active_selects_previous_and_reuses_capacity() {
        let mut session = Documents::new(2, 1024);
        session
            .insert("a.md".into(), doc("a.md", "A", ""), None)
            .unwrap();
        session
            .insert("b.md".into(), doc("b.md", "B", ""), None)
            .unwrap();
        assert!(session.check_room().is_err());
        session.close_id(2).unwrap();
        assert_eq!(session.snapshot().1, Some(1));
        assert!(session.check_room().is_ok());
        session
            .insert("c.md".into(), doc("c.md", "C", ""), None)
            .unwrap();
        assert_eq!(session.snapshot().1, Some(3));
    }

    #[test]
    fn reload_preserves_id_order_and_budget_on_failure() {
        let original = doc("a.md", "A", "");
        let bytes = payload_bytes(Path::new("a.md"), &original);
        let mut session = Documents::new(2, bytes + 2);
        session
            .insert("a.md".into(), original.clone(), None)
            .unwrap();
        assert!(session.replace_active(2, original.clone(), None).is_err());
        assert!(
            session
                .replace_active(1, doc("a.md", "long text", ""), None)
                .is_err()
        );
        assert_eq!(session.snapshot().2, original);
        assert_eq!(session.bytes, bytes);
        let next = doc("a.md", "BB", "");
        session.replace_active(1, next.clone(), None).unwrap();
        assert_eq!(session.snapshot().1, Some(1));
        assert_eq!(session.snapshot().2, next);
        assert_eq!(session.bytes, bytes + 1);
    }

    #[test]
    fn persisted_order_and_positions_are_bound_to_live_ids() {
        let mut session = Documents::default();
        let directory = std::env::current_dir().unwrap();
        let a = directory.join("a.md");
        let b = directory.join("b.md");
        session
            .insert(a.clone(), doc("a.md", "A", ""), None)
            .unwrap();
        session
            .insert(b.clone(), doc("b.md", "B", ""), None)
            .unwrap();
        session.select_id(1).unwrap();
        session.update_positions(&[(1, 600), (2, 250)]).unwrap();
        assert!(session.update_positions(&[(2, 0), (1, 0)]).is_err());
        assert!(session.update_positions(&[(1, 1001), (2, 0)]).is_err());
        let saved = session.saved_session();
        assert_eq!(saved.active, Some(0));
        assert_eq!(saved.entries, vec![(a, 600), (b.clone(), 250)]);
        session.close_id(1).unwrap();
        assert!(session.update_positions(&[(1, 600), (2, 250)]).is_err());
        assert_eq!(session.saved_session().entries, vec![(b, 250)]);
        assert_eq!(session.saved_session().active, Some(0));
    }

    #[test]
    fn byte_limit_does_not_mutate_existing_documents() {
        let first = doc("a.md", "A", "https://a.example/");
        let bytes = payload_bytes(Path::new("a.md"), &first);
        let mut session = Documents::new(64, bytes + 1);
        session.insert("a.md".into(), first.clone(), None).unwrap();
        assert_eq!(session.bytes, bytes);
        assert!(
            session
                .insert("b.md".into(), doc("b.md", "B", ""), None)
                .is_err()
        );
        assert_eq!(session.entries.len(), 1);
        assert_eq!(session.active, Some(0));
        assert_eq!(session.bytes, bytes);
        assert!(session.select(Path::new("a.md")));
        assert_eq!(session.snapshot().2, first);
    }
}

#[cfg(test)]
mod performance;

#[cfg(test)]
mod stress;
