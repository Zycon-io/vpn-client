//! Versione, diagnostica copiabile, aggiornamenti firmati.

use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_updater::UpdaterExt;

use crate::core::AppCore;
use crate::diagnostics::short_key;
use crate::error::{codes, AppError, AppResult};

type Core<'a> = State<'a, Arc<AppCore>>;

#[derive(Serialize)]
pub struct AppInfo {
    pub version: String,
    pub os: String,
    pub arch: String,
}

#[derive(Serialize)]
pub struct UpdateInfo {
    pub available: bool,
    pub version: Option<String>,
    pub notes: Option<String>,
}

fn update_err(e: impl std::fmt::Display) -> AppError {
    AppError::new(codes::UPDATE_FAILED).with_detail(e.to_string())
}

#[tauri::command]
pub fn app_info(app: AppHandle) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        os: std::env::consts::OS.to_owned(),
        arch: std::env::consts::ARCH.to_owned(),
    }
}

/// Rapporto per il supporto: stato, servizio, dispositivo, ultimi eventi. Niente segreti.
pub async fn report(app: &AppHandle, core: &AppCore) -> String {
    let mut out = vec![
        format!("Zycon VPN {}", app.package_info().version),
        format!("Sistema: {} {}", std::env::consts::OS, std::env::consts::ARCH),
        format!("Server: {}", core.api.origin()),
        format!("Portachiavi: {}", match &core.keyring_problem {
            None => "sistema".to_owned(),
            Some(why) => format!("non disponibile ({why})"),
        }),
    ];
    out.push(match core.vpnd.hello().await {
        Ok(h) => format!("Servizio: zycon-vpnd {} (protocollo {}, {})", h.version, h.protocol, h.platform),
        Err(e) => format!("Servizio: non raggiungibile ({}: {})", e.code, e.detail.unwrap_or_default()),
    });
    if let Ok(account) = core.account().await {
        out.push(format!("Account: {account}"));
        if let Some(d) = core.settings.get().devices.get(&account) {
            out.push(format!("Dispositivo: «{}» chiave #{} {}", d.name, d.user_key_id, short_key(&d.public_key)));
        }
    }
    let snap = core.tracker.snapshot();
    out.push(format!(
        "Tunnel: {:?} interfaccia={} connessione={} handshake={} rx={} tx={} cloud={:?}",
        snap.phase,
        snap.interface.unwrap_or_default(),
        snap.connection_id.map(|c| c.to_string()).unwrap_or_default(),
        snap.latest_handshake_unix.map(crate::diagnostics::utc_time).unwrap_or_else(|| "mai".into()),
        snap.rx_bytes,
        snap.tx_bytes,
        snap.server_connected,
    ));
    if !snap.skipped_routes.is_empty() {
        out.push(format!("Reti non instradate (coincidono con la LAN): {}", snap.skipped_routes.join(", ")));
    }
    out.push(String::new());
    out.push("Eventi:".to_owned());
    out.extend(core.diag.lines());
    out.join("\n")
}

#[tauri::command]
pub async fn diagnostics_report(app: AppHandle, core: Core<'_>) -> AppResult<String> {
    Ok(report(&app, &core).await)
}

#[tauri::command]
pub async fn diagnostics_copy(app: AppHandle, core: Core<'_>) -> AppResult<()> {
    let text = report(&app, &core).await;
    app.clipboard().write_text(text).map_err(|e| AppError::new(codes::INTERNAL).with_detail(e.to_string()))
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> AppResult<UpdateInfo> {
    let update = app.updater().map_err(update_err)?.check().await.map_err(update_err)?;
    Ok(match update {
        Some(u) => UpdateInfo { available: true, version: Some(u.version.clone()), notes: u.body.clone() },
        None => UpdateInfo { available: false, version: None, notes: None },
    })
}

/// Scarica, verifica la firma (chiave pubblica in `tauri.conf.json`), installa e riavvia.
#[tauri::command]
pub async fn update_install(app: AppHandle, core: Core<'_>) -> AppResult<()> {
    let update = app.updater().map_err(update_err)?.check().await.map_err(update_err)?
        .ok_or_else(|| AppError::new(codes::UPDATE_FAILED).with_detail("nessun aggiornamento"))?;
    core.diag.log(format!("installazione aggiornamento {}", update.version));
    update.download_and_install(|_, _| {}, || {}).await.map_err(update_err)?;
    app.restart()
}
