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
static DIALOG_OPEN: AtomicBool = AtomicBool::new(false);

pub fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let open = MenuItem::with_id(app, OPEN_ID, "Abrir…", true, Some("CmdOrCtrl+O"))?;
    let file = Submenu::with_items(app, "Arquivo", true, &[&open])?;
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
                &PredefinedMenuItem::copy(app, None)?,
                &PredefinedMenuItem::select_all(app, None)?,
            ],
        )?;
        Menu::with_items(app, &[&application, &file, &edit])
    }
    #[cfg(not(target_os = "macos"))]
    {
        Menu::with_items(app, &[&file])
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
