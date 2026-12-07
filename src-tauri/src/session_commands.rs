//! Narrow IPC: only session IDs, never filesystem paths.
use tauri::{AppHandle, Manager};

use crate::session::{Session, Snapshot};

#[tauri::command]
pub(crate) fn list_documents(app: AppHandle) -> Result<Snapshot, String> {
    let session = app.state::<Session>();
    let documents = session.0.lock().map_err(|_| "Sessão indisponível.")?;
    Ok(documents.snapshot())
}

#[tauri::command]
pub(crate) fn select_document(app: AppHandle, id: u32) -> Result<Snapshot, String> {
    let _guard = crate::drop_file::begin_session_change()?;
    let session = app.state::<Session>();
    let mut documents = session.0.lock().map_err(|_| "Sessão indisponível.")?;
    documents.select_id(id)?;
    Ok(documents.snapshot())
}

#[tauri::command]
pub(crate) fn close_document(app: AppHandle, id: u32) -> Result<Snapshot, String> {
    let _guard = crate::drop_file::begin_session_change()?;
    let session = app.state::<Session>();
    let mut documents = session.0.lock().map_err(|_| "Sessão indisponível.")?;
    documents.close_id(id)?;
    Ok(documents.snapshot())
}
