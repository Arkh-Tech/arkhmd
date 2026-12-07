//! History actions only; the UI never supplies a filesystem path.
use crate::settings::{
    SettingsError,
    recent::{RecentStore, Snapshot},
};
use tauri::{AppHandle, Manager};

fn history_error(_: SettingsError) -> String {
    "Não foi possível acessar ou salvar o histórico.".into()
}

#[tauri::command]
pub(crate) async fn get_recent(app: AppHandle) -> Result<Snapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<RecentStore>().snapshot().map_err(history_error)
    })
    .await
    .map_err(|_| "Histórico indisponível.")?
}

#[tauri::command]
pub(crate) async fn remove_recent(app: AppHandle, id: u32) -> Result<Snapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<RecentStore>().remove(id).map_err(history_error)
    })
    .await
    .map_err(|_| "Histórico indisponível.")?
}

#[tauri::command]
pub(crate) async fn clear_recent(app: AppHandle) -> Result<Snapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<RecentStore>().clear().map_err(history_error)
    })
    .await
    .map_err(|_| "Histórico indisponível.")?
}

#[tauri::command]
pub(crate) async fn set_recent_enabled(app: AppHandle, enabled: bool) -> Result<Snapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<RecentStore>()
            .set_enabled(enabled)
            .map_err(history_error)
    })
    .await
    .map_err(|_| "Histórico indisponível.")?
}

#[tauri::command]
pub(crate) async fn open_recent(
    app: AppHandle,
    id: u32,
) -> Result<crate::session::Snapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let window = app
            .get_webview_window("main")
            .ok_or("Janela indisponível.")?;
        crate::drop_file::reopen_recent(&window, id)
    })
    .await
    .map_err(|_| "Não foi possível abrir o documento recente.")?
}
