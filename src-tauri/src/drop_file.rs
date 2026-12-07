//! Only native drop, file picker or explicit process launch paths are accepted here.
use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::Manager;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

use crate::document::{MAX_DOCUMENT_BYTES, render_selected_with_resources, validate};
use crate::file_stamp::FileStamp;
use crate::renderer::{local_images::LocalImages, remote_images::RemoteImages};

static READING: AtomicBool = AtomicBool::new(false);

pub(crate) struct ReadingGuard;

pub(crate) fn begin_session_change() -> Result<ReadingGuard, String> {
    if READING.swap(true, Ordering::AcqRel) {
        return Err("Outra abertura de documento está em andamento. Tente novamente.".into());
    }
    Ok(ReadingGuard)
}

impl Drop for ReadingGuard {
    fn drop(&mut self) {
        READING.store(false, Ordering::Release);
    }
}

fn read_drop(paths: &[std::path::PathBuf]) -> Result<(String, String), String> {
    let [path] = paths else {
        return Err("Abra apenas um documento por vez.".into());
    };
    read_file(path)
}

fn inspect_file(path: &Path) -> Result<(&str, std::fs::Metadata), String> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Nome de arquivo inválido.")?;
    validate(name, "")?;
    let metadata = path
        .symlink_metadata()
        .map_err(|_| "Não foi possível acessar o arquivo.")?;
    if !crate::file_guard::regular(&metadata) {
        return Err("Selecione um arquivo Markdown regular, não um link ou diretório.".into());
    }
    if metadata.len() > MAX_DOCUMENT_BYTES as u64 {
        return Err("O documento excede o limite de 2 MiB.".into());
    }
    Ok((name, metadata))
}

fn read_file(path: &Path) -> Result<(String, String), String> {
    let (name, metadata) = inspect_file(path)?;
    let file = crate::file_guard::open_checked(path, &metadata)
        .map_err(|_| "Não foi possível abrir ou verificar o arquivo.")?;
    let mut bytes = Vec::new();
    file.take(MAX_DOCUMENT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Não foi possível ler o arquivo.")?;
    if bytes.len() > MAX_DOCUMENT_BYTES {
        return Err("O documento excede o limite de 2 MiB.".into());
    }
    let text =
        String::from_utf8(bytes).map_err(|_| "Codificação inválida. Abra um documento UTF-8.")?;
    validate(name, &text)?;
    Ok((name.to_owned(), text))
}

// Quote data for a JS string literal, not HTML or code. Rust's char escape_default
// produces ASCII escapes (including JS-compatible Unicode code point escapes).
fn js_string(value: &str) -> String {
    let escaped: String = value.chars().flat_map(char::escape_default).collect();
    format!("\"{escaped}\"")
}

pub(crate) fn deliver_error<R: tauri::Runtime>(webview: &tauri::WebviewWindow<R>, error: &str) {
    let detail = format!("{{error:{}}}", js_string(error));
    let script =
        format!("window.dispatchEvent(new CustomEvent('arkhmd-native-drop',{{detail:{detail}}}));");
    if let Err(error) = webview.eval(script) {
        eprintln!("ArkhMD: failed to deliver native file error: {error}");
    }
}

pub(crate) type OpenedDocument = (String, (String, Vec<String>));

fn render_native(
    webview: &tauri::WebviewWindow,
    paths: &[std::path::PathBuf],
) -> Result<OpenedDocument, String> {
    let (name, text) = read_drop(paths)?;
    let images = paths[0]
        .parent()
        .and_then(|parent| parent.canonicalize().ok())
        .filter(|root| root.is_dir())
        .map(|root| {
            let window = webview.clone();
            let message = format!(
                "Permitir a leitura das imagens locais referenciadas neste documento?\n\nPasta autorizada e subpastas:\n{}\n\nCancelar abre o Markdown sem as imagens.",
                root.display()
            );
            LocalImages::new(root, move || {
                window
                    .app_handle()
                    .dialog()
                    .message(message)
                    .title("ArkhMD — Imagens locais")
                    .buttons(MessageDialogButtons::OkCancel)
                    .parent(&window)
                    .blocking_show()
            })
        });
    // Discover only surviving img[src] attributes with the same sanitizer.
    // No local reads, DNS or HTTP take place in this discovery pass.
    let remote = Arc::new(Mutex::new(RemoteImages::default()));
    let _ = render_selected_with_resources(&name, &text, None, Some(Arc::clone(&remote)))?;
    let domains = remote
        .lock()
        .map_err(|_| "Estado de imagens indisponível.")?
        .domains();
    // Ask separately for network access, listing the actual requested hosts.
    // Local consent and loading run in the final rendering pass.
    let message = format!(
        "Carregar imagens remotas deste documento?\n\nDomínios solicitados:\n{}\n\nOs servidores poderão receber seu endereço IP e os caminhos solicitados. Cancelar mantém a leitura offline.",
        domains.join("\n")
    );
    let remote = if !domains.is_empty()
        && webview
            .app_handle()
            .dialog()
            .message(message)
            .title("ArkhMD — Imagens remotas")
            .buttons(MessageDialogButtons::OkCancel)
            .parent(webview)
            .blocking_show()
    {
        remote
            .lock()
            .map_err(|_| "Estado de imagens indisponível.")?
            .authorize();
        Some(remote)
    } else {
        None
    };
    let rendered = render_selected_with_resources(&name, &text, images, remote)?;
    Ok((name, rendered))
}

fn file_identity(path: &Path) -> Result<PathBuf, String> {
    inspect_file(path)?;
    path.canonicalize()
        .map_err(|_| "Não foi possível identificar o documento.".to_owned())
}

fn record_recent(webview: &tauri::WebviewWindow, key: &Path) {
    if let Err(error) = webview
        .app_handle()
        .state::<crate::settings::recent::RecentStore>()
        .record(key)
    {
        eprintln!("ArkhMD: recent history write failed: {error:?}");
    }
}

// Called only from the serialized native reader. Canonical paths identify
// snapshots; render_native still validates the supplied path.
fn open_in_session(
    webview: &tauri::WebviewWindow,
    paths: &[std::path::PathBuf],
) -> Result<(), String> {
    let [path] = paths else {
        return Err("Abra apenas um documento por vez.".into());
    };
    let key = file_identity(path)?;
    let session = webview.app_handle().state::<crate::session::Session>();
    {
        let mut documents = session
            .0
            .lock()
            .map_err(|_| "Sessão de documentos indisponível.".to_owned())?;
        if documents.select(&key) {
            drop(documents);
            record_recent(webview, &key);
            return Ok(());
        }
        documents.check_room()?;
    }
    // Never hold the session mutex during file I/O, rendering or consent dialogs.
    let stamp = FileStamp::read(&key)?;
    let document = render_native(webview, paths)?;
    if file_identity(path)? != key || FileStamp::read(&key)? != stamp {
        return Err("O arquivo mudou durante a leitura. Tente novamente.".into());
    }
    let mut documents = session
        .0
        .lock()
        .map_err(|_| "Sessão de documentos indisponível.".to_owned())?;
    documents.insert(key.clone(), document, Some(stamp))?;
    drop(documents);
    record_recent(webview, &key);
    Ok(())
}

// Only the active, already-authorized session ID may request a fresh read.
// The same native validation and per-opening image consent still apply.
pub(crate) fn reload_active(
    webview: &tauri::WebviewWindow,
    id: u32,
) -> Result<crate::session::Snapshot, String> {
    let _guard = begin_session_change()?;
    let session = webview.app_handle().state::<crate::session::Session>();
    let (path, _) = session
        .0
        .lock()
        .map_err(|_| "Sessão indisponível.")?
        .active_file(id)?;
    if file_identity(&path)? != path {
        return Err("O caminho do documento mudou. Abra o arquivo novamente.".into());
    }
    let stamp = FileStamp::read(&path)?;
    let document = render_native(webview, std::slice::from_ref(&path))?;
    if file_identity(&path)? != path || FileStamp::read(&path)? != stamp {
        return Err("O arquivo mudou durante a leitura. Tente novamente.".into());
    }
    let mut documents = session.0.lock().map_err(|_| "Sessão indisponível.")?;
    documents.replace_active(id, document, Some(stamp))?;
    Ok(documents.snapshot())
}

pub(crate) fn reopen_recent(
    webview: &tauri::WebviewWindow,
    id: u32,
) -> Result<crate::session::Snapshot, String> {
    let _guard = begin_session_change()?;
    let path = webview
        .app_handle()
        .state::<crate::settings::recent::RecentStore>()
        .path(id)?;
    open_in_session(webview, &[path])?;
    crate::session_commands::list_documents(webview.app_handle().clone())
}

// Conservative admission: raw HTML (even harmless HTML) and Markdown images
// require a manual reload, so automatic reload never changes resource consent.
fn allows_automatic_reload(markdown: &str) -> bool {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM;
    !Parser::new_ext(
        markdown.strip_prefix('\u{feff}').unwrap_or(markdown),
        options,
    )
    .any(|event| {
        matches!(
            event,
            Event::Start(Tag::Image { .. }) | Event::Html(_) | Event::InlineHtml(_)
        )
    })
}

// No render_native, consent callback, resource scopes or network in this path.
// None requests manual reload; the existing snapshot remains untouched.
pub(crate) fn auto_reload_active(
    webview: &tauri::WebviewWindow,
    id: u32,
) -> Result<Option<crate::session::Snapshot>, String> {
    let _guard = begin_session_change()?;
    let app = webview.app_handle();
    if !app
        .state::<crate::settings::SettingsStore>()
        .load_auto_reload()
        .map_err(|_| "Preferência de recarga indisponível.")?
    {
        return Ok(None);
    }
    let session = app.state::<crate::session::Session>();
    let (path, previous) = session
        .0
        .lock()
        .map_err(|_| "Sessão indisponível.")?
        .active_file(id)?;
    if file_identity(&path)? != path {
        return Err("O caminho do documento mudou. Abra o arquivo novamente.".into());
    }
    let stamp = FileStamp::read(&path)?;
    if previous.as_ref() == Some(&stamp) {
        return Ok(None);
    }
    let (name, text) = read_drop(std::slice::from_ref(&path))?;
    if !allows_automatic_reload(&text) {
        return Ok(None);
    }
    let rendered = render_selected_with_resources(&name, &text, None, None)?;
    if file_identity(&path)? != path || FileStamp::read(&path)? != stamp {
        return Err("O arquivo mudou durante a leitura. Tente novamente.".into());
    }
    let mut documents = session.0.lock().map_err(|_| "Sessão indisponível.")?;
    documents.replace_active(id, (name, rendered), Some(stamp))?;
    Ok(Some(documents.snapshot()))
}

// Restore only previously saved native paths. Never request resource scopes,
// consent dialogs, history changes or network access during startup.
pub(crate) fn restore_saved_session(webview: &tauri::WebviewWindow) -> Result<usize, String> {
    let _guard = begin_session_change()?;
    let app = webview.app_handle();
    let saved = app
        .state::<crate::settings::SettingsStore>()
        .load_reading_session()
        .map_err(|_| "Não foi possível ler a sessão salva.")?;
    if !saved.enabled || saved.entries.is_empty() {
        return Ok(0);
    }
    let session = app.state::<crate::session::Session>();
    // A native open may have already won the startup race. Do not merge a
    // persisted session into an explicitly opened one.
    if !session
        .0
        .lock()
        .map_err(|_| "Sessão indisponível.")?
        .positions()
        .is_empty()
    {
        return Ok(0);
    }
    let mut skipped = 0;
    let mut selected = None;
    for (index, (path, progress)) in saved.entries.into_iter().enumerate() {
        let result = (|| -> Result<(), String> {
            session
                .0
                .lock()
                .map_err(|_| "Sessão indisponível.")?
                .check_room()?;
            if file_identity(&path)? != path {
                return Err("O caminho do documento mudou.".into());
            }
            let stamp = FileStamp::read(&path)?;
            let (name, text) = read_drop(std::slice::from_ref(&path))?;
            let rendered = render_selected_with_resources(&name, &text, None, None)?;
            if file_identity(&path)? != path || FileStamp::read(&path)? != stamp {
                return Err("O arquivo mudou durante a leitura.".into());
            }
            let mut documents = session.0.lock().map_err(|_| "Sessão indisponível.")?;
            documents.insert(path, (name, rendered), Some(stamp))?;
            let id = documents.restore_progress(progress);
            if saved.active == Some(index) {
                selected = id;
            }
            Ok(())
        })();
        if result.is_err() {
            skipped += 1;
        }
    }
    let mut documents = session.0.lock().map_err(|_| "Sessão indisponível.")?;
    if let Some(id) = selected {
        documents.select_id(id)?;
    }
    Ok(skipped)
}

pub(crate) fn render_startup(
    webview: &tauri::WebviewWindow,
    paths: &[std::path::PathBuf],
) -> Result<(), String> {
    if READING.swap(true, Ordering::AcqRel) {
        return Err("Outra abertura de documento está em andamento.".into());
    }
    let _guard = ReadingGuard;
    open_in_session(webview, paths)
}

pub fn handle(webview: tauri::WebviewWindow, paths: &[std::path::PathBuf]) {
    handle_request(webview, paths, false);
}

pub(crate) fn handle_forwarded(webview: tauri::WebviewWindow, paths: &[std::path::PathBuf]) {
    handle_request(webview, paths, true);
}

fn handle_request(webview: tauri::WebviewWindow, paths: &[std::path::PathBuf], report_busy: bool) {
    // Serialize native reads, including any directory consent dialog.
    if READING.swap(true, Ordering::AcqRel) {
        if report_busy {
            deliver_error(
                &webview,
                "Outra abertura de documento está em andamento. Tente novamente.",
            );
        }
        return;
    }
    let guard = ReadingGuard;
    let paths = paths.to_vec();
    // File IO, parsing and the blocking native confirmation stay off the UI thread.
    std::thread::spawn(move || {
        let _guard = guard;
        let detail = match open_in_session(&webview, &paths) {
            Ok(_) => "{changed:true}".to_owned(),
            Err(error) => format!("{{error:{}}}", js_string(&error)),
        };
        let script = format!(
            "window.dispatchEvent(new CustomEvent('arkhmd-native-drop',{{detail:{detail}}}));"
        );
        if let Err(error) = webview.eval(script) {
            eprintln!("ArkhMD: failed to deliver native drop: {error}");
        } else {
            eprintln!("ArkhMD: native drop delivery scheduled");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{file_identity, js_string, read_drop};
    use std::path::Path;

    #[test]
    fn automatic_reload_rejects_images_and_raw_html_but_not_literal_code() {
        for source in [
            "![local](a.png)",
            "![remote][image]\n\n[image]: https://example.test/a.png",
            "<IMG SRC='a.png'>",
            "a <details>test</details>",
            "\u{feff}![local](a.png)",
        ] {
            assert!(!super::allows_automatic_reload(source), "{source}");
        }
        for source in [
            "# Title\n\n[link](https://example.test/)",
            "```html\n<img src='x'>\n```",
            "`![image](x)`",
            "\u{feff}# Title",
        ] {
            assert!(super::allows_automatic_reload(source), "{source}");
        }
    }

    #[test]
    fn rejects_empty_multiple_and_wrong_extension() {
        assert!(read_drop(&[]).is_err());
        assert!(read_drop(&["a.md".into(), "b.md".into()]).is_err());
        assert!(read_drop(&["a.txt".into()]).is_err());
    }

    #[test]
    fn equivalent_paths_share_the_same_identity() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let first = root.join("examples/welcome.md");
        let second = root.join("examples/../examples/welcome.md");
        assert_eq!(
            file_identity(&first).unwrap(),
            file_identity(&second).unwrap()
        );
        assert!(file_identity(&root.join("examples")).is_err());
        assert!(file_identity(&root.join("Cargo.toml")).is_err());
    }

    #[test]
    fn stress_native_read_boundary_and_invalid_bytes() {
        use std::{
            fs,
            time::{SystemTime, UNIX_EPOCH},
        };

        struct TestDirectory(std::path::PathBuf);
        impl Drop for TestDirectory {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("arkhmd-stress-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let directory = TestDirectory(path);
        let path = directory.0.join("test.md");
        let mut data = vec![b'x'; super::MAX_DOCUMENT_BYTES];
        fs::write(&path, &data).unwrap();
        assert_eq!(super::read_file(&path).unwrap().1.len(), data.len());
        data.push(b'x');
        fs::write(&path, &data).unwrap();
        assert!(super::read_file(&path).is_err());
        for invalid in [&b"\xff\xfe"[..], &b"a\0b"[..]] {
            fs::write(&path, invalid).unwrap();
            assert!(super::read_file(&path).is_err());
        }
        fs::write(&path, b"\xef\xbb\xbf# OK").unwrap();
        assert_eq!(super::read_file(&path).unwrap().1, "\u{feff}# OK");
    }

    #[test]
    fn quotes_data_without_executable_interpolation() {
        assert_eq!(
            js_string("\";alert(1)//\n🌱"),
            "\"\\\";alert(1)//\\n\\u{1f331}\""
        );
        assert_eq!(js_string("\\\r"), "\"\\\\\\r\"");
    }
}
