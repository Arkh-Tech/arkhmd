//! Narrow session policy and presentation checkpoint IPC. No paths from JS.
use crate::{session::Session, settings::SettingsStore};
use tauri::{AppHandle, Manager};

pub(crate) type RestoreSnapshot = (bool, Vec<(u32, u16)>);

#[tauri::command]
pub(crate) async fn get_session_restore(app: AppHandle) -> Result<RestoreSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let session = app.state::<Session>();
        let documents = session.0.lock().map_err(|_| "Sessão indisponível.")?;
        let enabled = app
            .state::<SettingsStore>()
            .load_reading_session()
            .map_err(|_| "Preferência de sessão indisponível.")?
            .enabled;
        Ok((enabled, documents.positions()))
    })
    .await
    .map_err(|_| "Preferência de sessão indisponível.")?
}

fn persist(
    app: &AppHandle,
    policy: Option<bool>,
    positions: Option<&[(u32, u16)]>,
) -> Result<(), String> {
    let session = app.state::<Session>();
    let mut documents = session.0.lock().map_err(|_| "Sessão indisponível.")?;
    if !documents.is_initialized() {
        return Err("Sessão ainda carregando.".into());
    }
    if policy.is_none() && documents.preserves_checkpoint() {
        return Ok(());
    }
    if policy != Some(false)
        && let Some(positions) = positions
    {
        documents.update_positions(positions)?;
    }
    app.state::<SettingsStore>()
        .save_reading_session(documents.saved_session(), policy)
        .map_err(|_| "Não foi possível salvar a sessão.")?;
    if policy.is_some() {
        documents.allow_checkpoint();
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn set_session_restore(
    app: AppHandle,
    enabled: bool,
    positions: Vec<(u32, u16)>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || persist(&app, Some(enabled), Some(&positions)))
        .await
        .map_err(|_| "Não foi possível salvar a preferência de sessão.")?
}

#[tauri::command]
pub(crate) async fn checkpoint_session(
    app: AppHandle,
    positions: Vec<(u32, u16)>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || persist(&app, None, Some(&positions)))
        .await
        .map_err(|_| "Não foi possível salvar a sessão.")?
}

// A normal close also saves the latest committed Rust document order and last
// received positions, even if the next DOM checkpoint has not arrived yet.
pub(crate) fn checkpoint_on_close(app: &AppHandle) {
    if let Err(error) = persist(app, None, None) {
        eprintln!("ArkhMD: session close checkpoint failed: {error}");
    }
}
