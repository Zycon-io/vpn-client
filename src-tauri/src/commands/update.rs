//! Aggiornamenti firmati: controllo e installazione, con l'avanzamento del download.

use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::UpdaterExt;

use crate::core::AppCore;
use crate::error::{codes, AppError, AppResult};

type Core<'a> = State<'a, Arc<AppCore>>;

/// Evento verso la UI durante il download (`update-progress`).
pub const PROGRESS_EVENT: &str = "update-progress";

#[derive(Serialize)]
pub struct UpdateInfo {
    pub available: bool,
    pub version: Option<String>,
    pub notes: Option<String>,
}

/// Byte scaricati e totale (assente se il server non manda `Content-Length`).
#[derive(Serialize, Clone)]
pub struct UpdateProgress {
    pub downloaded: u64,
    pub total: Option<u64>,
}

fn update_err(e: impl std::fmt::Display) -> AppError {
    AppError::new(codes::UPDATE_FAILED).with_detail(e.to_string())
}

/// Un evento per ogni punto percentuale (o per ogni MB se il totale non è noto):
/// i pezzi del download sono di pochi KB e un evento ciascuno intaserebbe la UI.
fn progress_step(downloaded: u64, total: Option<u64>) -> u64 {
    match total {
        Some(t) if t > 0 => downloaded.saturating_mul(100) / t,
        _ => downloaded >> 20,
    }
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
    let emitter = app.clone();
    let mut downloaded = 0u64;
    let mut last = u64::MAX;
    update.download_and_install(move |chunk, total| {
        downloaded += chunk as u64;
        let step = progress_step(downloaded, total);
        if step != last {
            last = step;
            let _ = emitter.emit(PROGRESS_EVENT, UpdateProgress { downloaded, total });
        }
    }, || {}).await.map_err(update_err)?;
    app.restart()
}

#[cfg(test)]
mod tests {
    use super::progress_step;

    #[test]
    fn un_passo_per_punto_percentuale_o_per_mb() {
        assert_eq!(progress_step(0, Some(1000)), 0);
        assert_eq!(progress_step(505, Some(1000)), 50);
        assert_eq!(progress_step(1000, Some(1000)), 100);
        assert_eq!(progress_step(3 << 20, None), 3);
        assert_eq!(progress_step(10, Some(0)), 0);
    }
}
