//! Comandi di accesso. Nessuno restituisce token: solo esito e utente.

use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::api::types::{Providers, VpnUser};
use crate::auth::LoginOutcome;
use crate::core::AppCore;
use crate::error::{codes, AppError, AppResult};

type Core<'a> = State<'a, Arc<AppCore>>;

#[derive(Serialize)]
pub struct SessionInfo {
    pub user: Option<VpnUser>,
    pub server_url: String,
    /// I token restano dopo la chiusura (portachiavi del sistema).
    pub keyring_persistent: bool,
    pub keyring_problem: Option<String>,
}

#[derive(Serialize)]
pub struct ProvidersInfo {
    #[serde(flatten)]
    pub providers: Providers,
    /// `false` se il server non espone l'elenco (si mostrano entrambi).
    pub known: bool,
}

#[tauri::command]
pub async fn session_restore(core: Core<'_>) -> AppResult<SessionInfo> {
    let user = core.auth.restore().await?;
    Ok(SessionInfo {
        user,
        server_url: core.api.origin(),
        keyring_persistent: core.api.session.persistent(),
        keyring_problem: core.keyring_problem.clone(),
    })
}

#[tauri::command]
pub async fn auth_login(core: Core<'_>, username: String, password: String) -> AppResult<LoginOutcome> {
    let out = core.auth.login(&username, &password).await;
    log_outcome(&core, "password", &out);
    out
}

#[tauri::command]
pub async fn auth_verify_otp(core: Core<'_>, code: String) -> AppResult<LoginOutcome> {
    let out = core.auth.verify_otp(&code).await;
    log_outcome(&core, "codice", &out);
    out
}

#[tauri::command]
pub async fn auth_retry(core: Core<'_>) -> AppResult<LoginOutcome> {
    core.auth.retry_login().await
}

#[tauri::command]
pub async fn auth_cancel(core: Core<'_>) -> AppResult<()> {
    core.auth.cancel_oauth();
    core.auth.cancel_pending().await;
    Ok(())
}

#[tauri::command]
pub async fn auth_providers(core: Core<'_>) -> AppResult<ProvidersInfo> {
    Ok(match core.api.providers().await? {
        Some(providers) => ProvidersInfo { providers, known: true },
        None => ProvidersInfo { providers: Providers { google: true, microsoft: true }, known: false },
    })
}

#[tauri::command]
pub async fn auth_oauth(app: AppHandle, core: Core<'_>, provider: String) -> AppResult<LoginOutcome> {
    let open = |url: &str| {
        app.opener().open_url(url, None::<&str>)
            .map_err(|e| AppError::new(codes::INTERNAL).with_detail(e.to_string()))
    };
    let out = core.auth.oauth(&provider, open).await;
    log_outcome(&core, &format!("oauth {provider}"), &out);
    out
}

#[tauri::command]
pub async fn auth_logout(core: Core<'_>, forget_device: bool) -> AppResult<()> {
    core.logout(forget_device).await
}

fn log_outcome(core: &AppCore, how: &str, out: &AppResult<LoginOutcome>) {
    match out {
        Ok(LoginOutcome::Done { user }) => core.diag.log(format!("accesso ({how}) come utente {}", user.id)),
        Ok(LoginOutcome::Otp) => core.diag.log(format!("accesso ({how}): serve il codice")),
        Err(e) => core.diag.log(format!("accesso ({how}) non riuscito: {}", e.code)),
    }
}
