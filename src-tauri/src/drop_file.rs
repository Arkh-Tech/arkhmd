//! Only native drop, file picker or explicit process launch paths are accepted here.
use std::{
    fs::File,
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

fn inspect_file(path: &Path) -> Result<&str, String> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Nome de arquivo inválido.")?;
    validate(name, "")?;
    let metadata = path
        .symlink_metadata()
        .map_err(|_| "Não foi possível acessar o arquivo.")?;
    if !metadata.is_file() {
        return Err("Selecione um arquivo Markdown regular, não um link ou diretório.".into());
    }
    if metadata.len() > MAX_DOCUMENT_BYTES as u64 {
        return Err("O documento excede o limite de 2 MiB.".into());
    }
    Ok(name)
}

fn read_file(path: &Path) -> Result<(String, String), String> {
    let name = inspect_file(path)?;
    let file = File::open(path).map_err(|_| "Não foi possível abrir o arquivo.")?;
    if !file
        .metadata()
        .map_err(|_| "Não foi possível verificar o arquivo.")?
        .is_file()
    {
        return Err("Selecione um arquivo Markdown regular.".into());
    }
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

// Called only from the serialized native reader. Canonical paths identify
// snapshots, not new read targets: render_native still validates the original.
fn open_in_session(
    webview: &tauri::WebviewWindow,
    paths: &[std::path::PathBuf],
) -> Result<OpenedDocument, String> {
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
        if let Some(document) = documents.select(&key) {
            return Ok(document);
        }
        documents.check_room()?;
    }
    // Never hold the session mutex during file I/O, rendering or consent dialogs.
    let document = render_native(webview, paths)?;
    let mut documents = session
        .0
        .lock()
        .map_err(|_| "Sessão de documentos indisponível.".to_owned())?;
    documents.insert(key, document)
}

pub(crate) fn render_startup(
    webview: &tauri::WebviewWindow,
    paths: &[std::path::PathBuf],
) -> Result<OpenedDocument, String> {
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
    fn quotes_data_without_executable_interpolation() {
        assert_eq!(
            js_string("\";alert(1)//\n🌱"),
            "\"\\\";alert(1)//\\n\\u{1f331}\""
        );
        assert_eq!(js_string("\\\r"), "\"\\\\\\r\"");
    }
}
