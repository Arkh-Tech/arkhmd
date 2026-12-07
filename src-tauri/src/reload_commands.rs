//! Narrow reload IPC: only the active native document ID, never a path.
use tauri::{AppHandle, Manager};

use crate::{
    file_stamp::FileStamp,
    session::{Session, Snapshot},
};

#[tauri::command]
pub(crate) async fn check_document_change(app: AppHandle, id: u32) -> Result<&'static str, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let session = app.state::<Session>();
        let (path, previous) = session
            .0
            .lock()
            .map_err(|_| "Sessão indisponível.")?
            .active_file(id)?;
        // Do not read content, images or URLs during a check. No session lock held.
        match FileStamp::read(&path) {
            Ok(current) if previous.as_ref() == Some(&current) => Ok("unchanged"),
            Ok(_) => Ok("changed"),
            Err(_) => Ok("unavailable"),
        }
    })
    .await
    .map_err(|_| "Verificação indisponível.")?
}

#[tauri::command]
pub(crate) async fn reload_document(app: AppHandle, id: u32) -> Result<Snapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let window = app
            .get_webview_window("main")
            .ok_or("Janela indisponível.")?;
        crate::drop_file::reload_active(&window, id)
    })
    .await
    .map_err(|_| "Não foi possível recarregar o documento.")?
}
