//! Narrow IPC for local preferences. No paths, arbitrary keys or document data.
use tauri::{AppHandle, Manager};

use crate::settings::{Settings, SettingsStore, Theme};

fn validate(theme: &str, zoom: u16) -> Result<Settings, String> {
    let theme = Theme::from_id(theme).ok_or("Tema inválido.")?;
    Settings::new(theme, zoom).map_err(|_| "Zoom inválido.".into())
}

#[tauri::command]
pub(crate) async fn get_settings(app: AppHandle) -> Result<(String, u16), String> {
    tauri::async_runtime::spawn_blocking(move || -> Result<(String, u16), String> {
        let settings = app.state::<SettingsStore>().load().map_err(|error| {
            eprintln!("ArkhMD: local preferences unavailable: {error:?}");
            "Não foi possível ler as preferências.".to_owned()
        })?;
        Ok((settings.theme().as_str().to_owned(), settings.zoom()))
    })
    .await
    .map_err(|_| "Não foi possível ler as preferências.")?
}

#[tauri::command]
pub(crate) async fn save_settings(app: AppHandle, theme: String, zoom: u16) -> Result<(), String> {
    let settings = validate(&theme, zoom)?;
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<SettingsStore>()
            .save(settings)
            .map_err(|error| {
                eprintln!("ArkhMD: local preferences save failed: {error:?}");
                "Não foi possível salvar as preferências.".to_owned()
            })
    })
    .await
    .map_err(|_| "Não foi possível salvar as preferências.")?
}

// Separate finite preferences: changing graphics must not rewrite theme/zoom.
#[tauri::command]
pub(crate) async fn get_graphics(
    app: AppHandle,
) -> Result<(bool, String, Option<String>, bool), String> {
    #[cfg(target_os = "linux")]
    {
        tauri::async_runtime::spawn_blocking(move || {
            use crate::settings::graphics;
            let saved = app
                .state::<SettingsStore>()
                .load_graphics()
                .map_err(|_| "Não foi possível ler o perfil gráfico.".to_owned())?;
            Ok((
                true,
                graphics::active_mode().to_owned(),
                saved.map(|mode| mode.as_str().to_owned()),
                graphics::override_mode().is_some(),
            ))
        })
        .await
        .map_err(|_| "Não foi possível ler o perfil gráfico.")?
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Ok((false, "system".to_owned(), None, false))
    }
}

#[tauri::command]
pub(crate) async fn save_graphics(app: AppHandle, mode: String) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let mode =
            crate::settings::graphics::Mode::from_id(&mode).ok_or("Perfil gráfico inválido.")?;
        tauri::async_runtime::spawn_blocking(move || {
            app.state::<SettingsStore>()
                .save_graphics(mode)
                .map_err(|_| "Não foi possível salvar o perfil gráfico.".to_owned())
        })
        .await
        .map_err(|_| "Não foi possível salvar o perfil gráfico.")?
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (app, mode);
        Err("Perfis gráficos disponíveis somente no Linux.".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_accepts_only_known_theme_and_zoom_values() {
        assert_eq!(
            validate("charm-light", 160).unwrap(),
            Settings::new(Theme::CharmLight, 160).unwrap()
        );
        for invalid in ["", "../settings.conf", "ARKH-DARK", "unknown"] {
            assert!(validate(invalid, 100).is_err());
        }
        for invalid in [0, 79, 85, 161, u16::MAX] {
            assert!(validate("arkh-dark", invalid).is_err());
        }
    }
}
