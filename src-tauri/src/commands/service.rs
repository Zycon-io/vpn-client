//! Stato, installazione, aggiornamento e rimozione del servizio `zycon-vpnd` dall'app.

use std::sync::Arc;

use tauri::{AppHandle, State};

use crate::core::AppCore;
use crate::error::AppResult;
use crate::service_setup::{self, ServiceStatus};

type Core<'a> = State<'a, Arc<AppCore>>;

#[tauri::command]
pub async fn service_status(core: Core<'_>) -> AppResult<ServiceStatus> {
    Ok(service_setup::status(core.vpnd.as_ref()).await)
}

/// Chiede la password d'amministratore, installa (o aggiorna) e verifica che risponda.
#[tauri::command]
pub async fn service_install(core: Core<'_>) -> AppResult<ServiceStatus> {
    core.diag.log("installazione del servizio");
    let result = service_setup::install(core.vpnd.as_ref()).await;
    match &result {
        Ok(s) => core.diag.log(format!("servizio installato: {:?} {}", s.state, s.installed.as_deref().unwrap_or("?"))),
        Err(e) => core.diag.log(format!("installazione del servizio: {} {}", e.code, e.detail.as_deref().unwrap_or(""))),
    }
    result
}

#[tauri::command]
pub async fn service_uninstall(core: Core<'_>) -> AppResult<ServiceStatus> {
    if core.tracker.active_account().is_some() {
        let _ = core.disconnect().await;
    }
    core.diag.log("disinstallazione del servizio");
    service_setup::uninstall(core.vpnd.as_ref()).await
}

/// Linux: riapre l'app nel gruppo `zycon-vpn` (appena aggiunto) ed esce da questa.
#[tauri::command]
pub fn service_relaunch(app: AppHandle, core: Core<'_>) -> AppResult<()> {
    service_setup::relaunch()?;
    core.diag.log("riavvio dell'app nel gruppo zycon-vpn");
    app.exit(0);
    Ok(())
}
