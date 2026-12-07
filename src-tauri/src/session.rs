//! In-memory native documents. Paths remain in Rust; each snapshot owns its
//! sanitized HTML and external-link catalog. No filesystem access from IPC.
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

use crate::drop_file::OpenedDocument;

// Provisional safety ceilings for this increment, not measured memory usage.
const MAX_OPEN_DOCUMENTS: usize = 64;
const MAX_SESSION_BYTES: usize = 64 * 1024 * 1024;

struct Entry {
    id: u32,
    path: PathBuf,
    document: OpenedDocument,
}

pub(crate) struct Documents {
    entries: Vec<Entry>,
    bytes: usize,
    max_entries: usize,
    max_bytes: usize,
    // Last accepted selection, not an acknowledgement of WebView presentation.
    active: Option<usize>,
    next_id: u32,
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
        }
    }

    fn activate(&mut self, index: usize) -> Option<OpenedDocument> {
        self.active = Some(index);
        self.active
            .and_then(|active| self.entries.get(active))
            .map(|entry| entry.document.clone())
    }

    pub(crate) fn select(&mut self, path: &Path) -> Option<OpenedDocument> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.path.as_path() == path)?;
        self.activate(index)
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
    ) -> Result<OpenedDocument, String> {
        if let Some(existing) = self.select(&path) {
            return Ok(existing);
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
        self.entries.push(Entry { id, path, document });
        self.bytes += bytes;
        self.activate(index)
            .ok_or_else(|| "Documento indisponível.".into())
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
        assert_eq!(session.insert("a/README.md".into(), a.clone()).unwrap(), a);
        assert_eq!(session.insert("b/README.md".into(), b.clone()).unwrap(), b);
        assert_eq!(session.active, Some(1));
        assert_eq!(session.select(Path::new("a/README.md")), Some(a.clone()));
        assert_eq!(session.active, Some(0));
        assert_eq!(session.entries.len(), 2);
        assert_eq!(session.select(Path::new("missing.md")), None);
        assert_eq!(session.active, Some(0));
        assert_eq!(session.insert("a/README.md".into(), b.clone()).unwrap(), a);
        assert_eq!(session.entries.len(), 2);
        assert_eq!(session.select(Path::new("b/README.md")), Some(b));
    }

    #[test]
    fn count_limit_preserves_existing_selection_and_allows_reselection() {
        let mut session = Documents::default();
        for n in 0..MAX_OPEN_DOCUMENTS {
            session
                .insert(format!("{n}.md").into(), doc("x.md", "x", ""))
                .unwrap();
        }
        let bytes = session.bytes;
        assert!(
            session
                .insert("extra.md".into(), doc("x.md", "x", ""))
                .is_err()
        );
        assert_eq!(session.active, Some(MAX_OPEN_DOCUMENTS - 1));
        assert_eq!(session.bytes, bytes);
        assert!(session.select(Path::new("0.md")).is_some());
        assert_eq!(session.active, Some(0));
    }

    #[test]
    fn close_releases_budget_and_preserves_selection() {
        let mut session = Documents::default();
        for n in 1..=3 {
            session
                .insert(format!("{n}.md").into(), doc("same.md", "x", ""))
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
            .insert("2.md".into(), doc("same.md", "new", ""))
            .unwrap();
        assert_eq!(session.snapshot().1, Some(4));
    }

    #[test]
    fn closing_last_active_selects_previous_and_reuses_capacity() {
        let mut session = Documents::new(2, 1024);
        session.insert("a.md".into(), doc("a.md", "A", "")).unwrap();
        session.insert("b.md".into(), doc("b.md", "B", "")).unwrap();
        assert!(session.check_room().is_err());
        session.close_id(2).unwrap();
        assert_eq!(session.snapshot().1, Some(1));
        assert!(session.check_room().is_ok());
        session.insert("c.md".into(), doc("c.md", "C", "")).unwrap();
        assert_eq!(session.snapshot().1, Some(3));
    }

    #[test]
    fn byte_limit_does_not_mutate_existing_documents() {
        let first = doc("a.md", "A", "https://a.example/");
        let bytes = payload_bytes(Path::new("a.md"), &first);
        let mut session = Documents::new(64, bytes + 1);
        session.insert("a.md".into(), first.clone()).unwrap();
        assert_eq!(session.bytes, bytes);
        assert!(session.insert("b.md".into(), doc("b.md", "B", "")).is_err());
        assert_eq!(session.entries.len(), 1);
        assert_eq!(session.active, Some(0));
        assert_eq!(session.bytes, bytes);
        assert_eq!(session.select(Path::new("a.md")), Some(first));
    }
}
