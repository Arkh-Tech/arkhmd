//! Specific IPC for the opt-in, offline reload path.
use tauri::{AppHandle, Manager};

use crate::session::Snapshot;

// Automatic reload is independently authorized by the saved finite preference.
#[tauri::command]
pub(crate) async fn get_auto_reload(app: AppHandle) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::settings::SettingsStore>()
            .load_auto_reload()
            .map_err(|_| "Não foi possível ler a preferência de recarga.".to_owned())
    })
    .await
    .map_err(|_| "Não foi possível ler a preferência de recarga.")?
}

#[tauri::command]
pub(crate) async fn set_auto_reload(app: AppHandle, automatic: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::settings::SettingsStore>()
            .save_auto_reload(automatic)
            .map_err(|_| "Não foi possível salvar a preferência de recarga.".to_owned())
    })
    .await
    .map_err(|_| "Não foi possível salvar a preferência de recarga.")?
}

#[tauri::command]
pub(crate) async fn auto_reload_document(
    app: AppHandle,
    id: u32,
) -> Result<Option<Snapshot>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let window = app
            .get_webview_window("main")
            .ok_or("Janela indisponível.")?;
        crate::drop_file::auto_reload_active(&window, id)
    })
    .await
    .map_err(|_| "Não foi possível recarregar automaticamente.")?
}
