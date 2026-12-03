//! Only confirmed HTTP(S) destinations may reach the Rust Opener API.
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_opener::OpenerExt;

use crate::renderer::external_links::validated_url;

static CONFIRMING: AtomicBool = AtomicBool::new(false);

struct ConfirmationGuard;

impl Drop for ConfirmationGuard {
    fn drop(&mut self) {
        CONFIRMING.store(false, Ordering::Release);
    }
}

#[tauri::command]
pub async fn open_external_link(app: AppHandle, url: String) -> Result<bool, String> {
    let url = validated_url(&url).ok_or("Endereço externo inválido ou não permitido.")?;
    if CONFIRMING.swap(true, Ordering::AcqRel) {
        return Err("Já existe uma confirmação de abertura em andamento.".into());
    }
    let guard = ConfirmationGuard;
    // Blocking native dialog and OS launch stay off the UI thread.
    tauri::async_runtime::spawn_blocking(move || -> Result<bool, String> {
        let _guard = guard;
        let window = app
            .get_webview_window("main")
            .ok_or("Janela principal indisponível.")?;
        let accepted = app
            .dialog()
            .message(format!("Abrir no navegador padrão?\n\n{url}"))
            .title("ArkhMD — Link externo")
            .buttons(MessageDialogButtons::OkCancel)
            .parent(&window)
            .blocking_show();
        if !accepted {
            return Ok(false);
        }
        app.opener()
            .open_url(url, None::<&str>)
            .map_err(|_| "Não foi possível solicitar a abertura no navegador padrão.")?;
        Ok(true)
    })
    .await
    .map_err(|_| "Não foi possível concluir a confirmação do link externo.")?
}
