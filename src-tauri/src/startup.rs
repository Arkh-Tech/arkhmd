//! Single-document launch requests from process arguments or native OS events.
use std::{ffi::OsString, path::PathBuf, sync::Mutex};
use tauri::{AppHandle, Manager};

use crate::drop_file;

type LaunchRequest = Result<Option<PathBuf>, String>;

pub(crate) struct Startup(Mutex<Option<LaunchRequest>>);

impl Startup {
    pub(crate) fn new() -> Self {
        Self(Mutex::new(Some(parse_args(std::env::args_os().skip(1)))))
    }

    fn take(&self) -> Option<LaunchRequest> {
        match self.0.lock() {
            Ok(mut request) => request.take(),
            Err(_) => Some(Err("Estado de inicialização indisponível.".into())),
        }
    }
}

fn parse_args(args: impl IntoIterator<Item = OsString>) -> LaunchRequest {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Ok(None);
    };
    let path = if first == "--" {
        let Some(path) = args.next() else {
            return Ok(None);
        };
        path
    } else {
        if first.as_encoded_bytes().starts_with(b"-") {
            return Err("Informe um único arquivo Markdown, sem opções.".into());
        }
        first
    };
    if args.next().is_some() || path.is_empty() {
        return Err("Abra apenas um documento por vez.".into());
    }
    if path.to_str().is_some_and(|value| value.contains("://")) {
        return Err("Selecione um arquivo Markdown, não uma URL.".into());
    }
    let path = PathBuf::from(path);
    // Windows drive-relative and root-relative paths depend on process-local
    // drive state and cannot be reliably forwarded between processes.
    #[cfg(target_os = "windows")]
    if !path.is_absolute()
        && (path.has_root()
            || matches!(
                path.components().next(),
                Some(std::path::Component::Prefix(_))
            ))
    {
        return Err("Caminho relativo ambíguo.".into());
    }
    Ok(Some(path))
}

// Single-instance transports supply UTF-8 arguments and the second process's cwd.
// Do not resolve relative paths against the primary instance or canonicalize symlinks.
fn forwarded_request(args: Vec<String>, cwd: String) -> LaunchRequest {
    let path = parse_args(args.into_iter().skip(1).map(OsString::from))?;
    let Some(path) = path else {
        return Ok(None);
    };
    if path.to_string_lossy().contains('\u{fffd}') {
        return Err("Caminho recebido com codificação inválida.".into());
    }
    if path.is_absolute() {
        return Ok(Some(path));
    }
    if path.has_root()
        || matches!(
            path.components().next(),
            Some(std::path::Component::Prefix(_))
        )
    {
        return Err("Caminho relativo ambíguo.".into());
    }
    if cwd.contains('\u{fffd}') {
        return Err("Diretório de origem inválido.".into());
    }
    let cwd = PathBuf::from(cwd);
    if !cwd.is_absolute() {
        return Err("Diretório de origem inválido.".into());
    }
    Ok(Some(cwd.join(path)))
}

#[derive(Default)]
struct ForwardState {
    ready: bool,
    pending: Option<Result<PathBuf, String>>,
}

#[derive(Default)]
pub(crate) struct ForwardedLaunches(Mutex<ForwardState>);

fn dispatch(app: &AppHandle, request: Result<PathBuf, String>) {
    if let Some(window) = app.get_webview_window("main") {
        match request {
            Ok(path) => drop_file::handle_forwarded(window, &[path]),
            Err(error) => drop_file::deliver_error(&window, &error),
        }
    }
}

pub(crate) fn forwarded(app: &AppHandle, args: Vec<String>, cwd: String) {
    submit_launch(app, forwarded_request(args, cwd));
}

// Finder delivers file URLs through Launch Services instead of process argv.
// Use the URL library's native path conversion, never manually split/decode.
#[cfg(any(target_os = "macos", all(test, unix)))]
fn opened_request(urls: &[tauri::Url]) -> LaunchRequest {
    let [url] = urls else {
        return Err("Abra apenas um documento por vez.".into());
    };
    if url.scheme() != "file"
        || url.host_str().is_some_and(|host| host != "localhost")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("Selecione um arquivo Markdown local, não uma URL.".into());
    }
    let path = url
        .to_file_path()
        .map_err(|_| "Caminho do documento inválido.".to_owned())?;
    if !path.is_absolute() || path.as_os_str().as_encoded_bytes().contains(&0) {
        return Err("Caminho do documento inválido.".into());
    }
    Ok(Some(path))
}

#[cfg(target_os = "macos")]
pub(crate) fn opened(app: &AppHandle, urls: &[tauri::Url]) {
    submit_launch(app, opened_request(urls));
}

fn submit_launch(app: &AppHandle, request: LaunchRequest) {
    let handle = app.clone();
    // The callback may run on an OS IPC thread. Window operations stay on the UI thread.
    if app
        .run_on_main_thread(move || {
            if let Some(window) = handle.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            let request = match request {
                Ok(None) => return,
                Ok(Some(path)) => Ok(path),
                Err(error) => Err(error),
            };
            {
                let state = handle.state::<ForwardedLaunches>();
                let Ok(mut state) = state.0.lock() else {
                    return;
                };
                if !state.ready {
                    // A single bounded slot: most recent launch wins during startup.
                    state.pending = Some(request);
                    return;
                }
            }
            dispatch(&handle, request);
        })
        .is_err()
    {
        eprintln!("ArkhMD: failed to schedule forwarded launch");
    }
}

pub(crate) fn finish_initial(app: &AppHandle) {
    // Use the same UI-thread ordering as forwarded(), without holding a lock
    // while calling the WebView from the async command's worker thread.
    let handle = app.clone();
    if app
        .run_on_main_thread(move || {
            let pending = {
                let state = handle.state::<ForwardedLaunches>();
                let Ok(mut state) = state.0.lock() else {
                    return;
                };
                state.ready = true;
                state.pending.take()
            };
            if let Some(request) = pending {
                dispatch(&handle, request);
            }
        })
        .is_err()
    {
        eprintln!("ArkhMD: failed to finish forwarded-launch initialization");
    }
}

// Consume the startup request once and return only a warning, if any.
// list_documents supplies the initial HTML and catalog after initialization.
pub(crate) async fn initial_document(app: AppHandle) -> Option<String> {
    let request = app.state::<Startup>().take();
    let path = match request {
        Some(Ok(Some(path))) => path,
        None => return None,
        Some(Err(error)) => return Some(error),
        Some(Ok(None)) => {
            let Some(window) = app.get_webview_window("main") else {
                return Some("Janela principal indisponível.".into());
            };
            return match tauri::async_runtime::spawn_blocking(move || {
                drop_file::restore_saved_session(&window)
            })
            .await
            {
                Ok(Ok(skipped)) => (skipped > 0).then(|| {
                    format!("{skipped} documento(s) da sessão não puderam ser restaurados.")
                }),
                Ok(Err(error)) => Some(error),
                Err(_) => Some("Falha ao restaurar a sessão.".into()),
            };
        }
    };
    let Some(window) = app.get_webview_window("main") else {
        return Some("Janela principal indisponível.".into());
    };
    let result = tauri::async_runtime::spawn_blocking(move || {
        // Keep relative paths relative to the launching process, not the app assets.
        let path = std::path::absolute(path)
            .map_err(|_| "Caminho do documento indisponível.".to_owned())?;
        drop_file::render_startup(&window, &[path])
    })
    .await;
    match result {
        Ok(Ok(())) => None,
        Ok(Err(error)) => Some(error),
        Err(_) => Some("Falha ao processar o documento inicial.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::{Startup, forwarded_request, parse_args};
    use std::{ffi::OsString, path::PathBuf, sync::Mutex};

    fn parse(args: &[&str]) -> super::LaunchRequest {
        parse_args(args.iter().copied().map(OsString::from))
    }

    #[test]
    fn accepts_one_path_without_splitting_spaces_or_unicode() {
        assert_eq!(parse(&[]).unwrap(), None);
        assert_eq!(parse(&["--"]).unwrap(), None);
        for path in ["manual.md", "pasta com espaço/ação.MARKDOWN"] {
            assert_eq!(parse(&[path]).unwrap(), Some(PathBuf::from(path)));
        }
        assert_eq!(
            parse(&["--", "-manual.md"]).unwrap(),
            Some(PathBuf::from("-manual.md"))
        );
    }

    #[test]
    fn rejects_options_multiple_files_empty_arguments_and_urls() {
        for args in [
            &["-manual.md"][..],
            &["a.md", "b.md"],
            &["--", "a.md", "b.md"],
            &[""],
            &["https://example.test/a.md"],
            &["file:///tmp/a.md"],
        ] {
            assert!(parse(args).is_err(), "accepted {args:?}");
        }
    }

    #[test]
    fn forwarded_paths_use_sender_directory() {
        let cwd = std::env::current_dir().unwrap();
        let argv = |path: &str| vec!["arkhmd".into(), path.into()];
        assert_eq!(
            forwarded_request(
                argv("pasta com espaço/ação.md"),
                cwd.to_str().unwrap().into(),
            )
            .unwrap(),
            Some(cwd.join("pasta com espaço/ação.md"))
        );
        let absolute = cwd.join("manual.md");
        assert_eq!(
            forwarded_request(argv(absolute.to_str().unwrap()), String::new()).unwrap(),
            Some(absolute)
        );
        assert!(forwarded_request(argv("manual.md"), "relative".into()).is_err());
        assert!(forwarded_request(argv("\u{fffd}.md"), cwd.to_str().unwrap().into()).is_err());
        assert!(forwarded_request(argv("https://example.test/a.md"), String::new()).is_err());
        assert!(
            forwarded_request(
                vec!["arkhmd".into(), "a.md".into(), "b.md".into()],
                String::new(),
            )
            .is_err()
        );
        assert_eq!(
            forwarded_request(vec!["arkhmd".into()], String::new()).unwrap(),
            None
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_launch_rejects_ambiguous_drive_paths() {
        for path in [r"C:manual.md", r"\manual.md", r"/manual.md"] {
            assert!(parse(&[path]).is_err(), "accepted {path}");
        }
        for path in [r"C:\docs\ação com espaço.md", r"docs\manual.md"] {
            assert_eq!(parse(&[path]).unwrap(), Some(PathBuf::from(path)));
        }
    }

    #[cfg(unix)]
    #[test]
    fn opened_file_urls_preserve_spaces_unicode_and_literal_percent() {
        let path = PathBuf::from("/tmp/ação com espaço %20 #.md");
        let url = tauri::Url::from_file_path(&path).unwrap();
        assert_eq!(super::opened_request(&[url]).unwrap(), Some(path));
    }

    #[cfg(unix)]
    #[test]
    fn opened_file_urls_reject_nonlocal_multiple_and_invalid_requests() {
        for url in [
            "https://example.test/a.md",
            "file://server/a.md",
            "file:///tmp/a.md?query",
            "file:///tmp/a.md#fragment",
            "file:///tmp/a%00.md",
        ] {
            let url = tauri::Url::parse(url).unwrap();
            assert!(super::opened_request(&[url]).is_err());
        }
        let url = tauri::Url::parse("file:///tmp/a.md").unwrap();
        assert!(super::opened_request(&[]).is_err());
        assert!(super::opened_request(&[url.clone(), url]).is_err());
    }

    #[test]
    fn launch_request_is_consumed_only_once() {
        let state = Startup(Mutex::new(Some(parse(&["manual.md"]))));
        assert_eq!(
            state.take().unwrap().unwrap(),
            Some(PathBuf::from("manual.md"))
        );
        assert!(state.take().is_none());
    }
}
