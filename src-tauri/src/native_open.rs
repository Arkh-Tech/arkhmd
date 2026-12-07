//! Native menu and file picker. No path is accepted from JavaScript.
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "macos")]
use tauri::menu::PredefinedMenuItem;
use tauri::{
    AppHandle, Manager,
    menu::{Menu, MenuItem, Submenu},
};
use tauri_plugin_dialog::DialogExt;

pub(crate) const OPEN_ID: &str = "open-markdown";
pub(crate) const FIND_ID: &str = "find-markdown";
pub(crate) const ZOOM_IN_ID: &str = "reader-zoom-in";
pub(crate) const ZOOM_IN_SHIFT_ID: &str = "reader-zoom-in-shift";
pub(crate) const ZOOM_IN_NUMPAD_ID: &str = "reader-zoom-in-numpad";
pub(crate) const ZOOM_OUT_ID: &str = "reader-zoom-out";
pub(crate) const ZOOM_OUT_NUMPAD_ID: &str = "reader-zoom-out-numpad";
pub(crate) const ZOOM_RESET_ID: &str = "reader-zoom-reset";

// Fixed scripts only: never interpolate a menu ID or document content into eval.
pub(crate) fn zoom_event(id: &str) -> Option<&'static str> {
    match id {
        ZOOM_IN_ID | ZOOM_IN_SHIFT_ID | ZOOM_IN_NUMPAD_ID => {
            Some("window.dispatchEvent(new Event('arkhmd-zoom-in'));")
        }
        ZOOM_OUT_ID | ZOOM_OUT_NUMPAD_ID => {
            Some("window.dispatchEvent(new Event('arkhmd-zoom-out'));")
        }
        ZOOM_RESET_ID => Some("window.dispatchEvent(new Event('arkhmd-zoom-reset'));"),
        _ => None,
    }
}
static DIALOG_OPEN: AtomicBool = AtomicBool::new(false);

pub fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let open = MenuItem::with_id(app, OPEN_ID, "Abrir…", true, Some("CmdOrCtrl+O"))?;
    let find = MenuItem::with_id(app, FIND_ID, "Pesquisar…", true, Some("CmdOrCtrl+F"))?;
    let file = Submenu::with_items(app, "Arquivo", true, &[&open])?;
    let zoom_in = MenuItem::with_id(
        app,
        ZOOM_IN_ID,
        "Aumentar texto",
        true,
        Some("CmdOrCtrl+Equal"),
    )?;
    let zoom_in_shift = MenuItem::with_id(
        app,
        ZOOM_IN_SHIFT_ID,
        "Aumentar texto (+)",
        true,
        Some("CmdOrCtrl+Shift+Equal"),
    )?;
    let zoom_in_numpad = MenuItem::with_id(
        app,
        ZOOM_IN_NUMPAD_ID,
        "Aumentar texto (teclado numérico)",
        true,
        Some("CmdOrCtrl+NumpadAdd"),
    )?;
    let zoom_out = MenuItem::with_id(
        app,
        ZOOM_OUT_ID,
        "Reduzir texto",
        true,
        Some("CmdOrCtrl+Minus"),
    )?;
    let zoom_out_numpad = MenuItem::with_id(
        app,
        ZOOM_OUT_NUMPAD_ID,
        "Reduzir texto (teclado numérico)",
        true,
        Some("CmdOrCtrl+NumpadSubtract"),
    )?;
    let zoom_reset = MenuItem::with_id(
        app,
        ZOOM_RESET_ID,
        "Restaurar tamanho do texto",
        true,
        Some("CmdOrCtrl+0"),
    )?;
    let view = Submenu::with_items(
        app,
        "Exibir",
        true,
        &[
            &zoom_in,
            &zoom_out,
            &zoom_reset,
            &zoom_in_shift,
            &zoom_in_numpad,
            &zoom_out_numpad,
        ],
    )?;
    // Keep standard macOS application and editing commands (including Copy).
    #[cfg(target_os = "macos")]
    {
        let application = Submenu::with_items(
            app,
            "ArkhMD",
            true,
            &[&PredefinedMenuItem::quit(app, None)?],
        )?;
        let edit = Submenu::with_items(
            app,
            "Editar",
            true,
            &[
                &find,
                &PredefinedMenuItem::copy(app, None)?,
                &PredefinedMenuItem::select_all(app, None)?,
            ],
        )?;
        Menu::with_items(app, &[&application, &file, &edit, &view])
    }
    #[cfg(not(target_os = "macos"))]
    {
        let edit = Submenu::with_items(app, "Editar", true, &[&find])?;
        Menu::with_items(app, &[&file, &edit, &view])
    }
}

pub fn open_dialog(app: &AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or("Janela principal indisponível.")?;
    if DIALOG_OPEN.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let dialog = app
        .dialog()
        .file()
        .set_title("Abrir documento Markdown")
        .add_filter("Markdown", &["md", "markdown"])
        .set_parent(&window);
    dialog.pick_file(move |selection| {
        if let Some(file) = selection {
            match file.into_path() {
                Ok(path) => crate::drop_file::handle(window, &[path]),
                Err(_) => {
                    crate::drop_file::deliver_error(&window, "Selecione um arquivo local válido.")
                }
            }
        }
        DIALOG_OPEN.store(false, Ordering::Release);
    });
    Ok(())
}

#[tauri::command]
pub fn open_document_dialog(app: AppHandle) -> Result<(), String> {
    open_dialog(&app)
}
