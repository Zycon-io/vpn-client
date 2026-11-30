//! Installazione del servizio `zycon-vpnd` dall'app, quando il pacchetto non l'ha fatto
//! (AppImage su Linux, `.app`/`.dmg` su macOS) o quando l'app aggiornata porta un servizio
//! più nuovo. Un clic: password d'amministratore, file in percorsi stabili, avvio, verifica
//! della versione con `daemon.hello`. Windows: lo fa l'installer NSIS.

mod busy;
mod elevate;
// Nei test si compilano entrambi (su Unix): gli script si provano anche da Linux.
#[cfg(any(target_os = "linux", all(test, unix)))]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod linux;
#[cfg(any(target_os = "macos", all(test, unix)))]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod macos;
mod probe;
mod status;
mod version;
#[cfg(all(test, unix))]
mod script_tests;
#[cfg(all(test, target_os = "linux"))]
mod script_tests_linux;
#[cfg(all(test, unix))]
mod script_tests_macos;
#[cfg(test)]
mod status_tests;

pub use status::{Health, ServiceStatus};

use std::time::Duration;

use crate::error::{codes, AppError, AppResult};
use crate::vpnd::VpnService;

pub async fn status(vpnd: &dyn VpnService) -> ServiceStatus {
    status::evaluate(&vpnd.hello().await, &probe::probe())
}

/// Installa o aggiorna, poi aspetta che il servizio risponda (fino a 15 s).
pub async fn install(vpnd: &dyn VpnService) -> AppResult<ServiceStatus> {
    let _busy = busy::BusyGuard::take()?;
    let binary = probe::bundled_binary()
        .ok_or_else(|| AppError::new(elevate::UNSUPPORTED).with_detail("zycon-vpnd non è dentro l'app"))?;
    let user = probe::current_user().ok_or_else(|| AppError::new(codes::INTERNAL).with_detail("utente sconosciuto"))?;
    platform::install(&binary, &user).await?;
    let mut last = status(vpnd).await;
    for _ in 0..50 {
        if last.state != Health::Missing {
            return Ok(last);
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        last = status(vpnd).await;
    }
    let detail = last.error.and_then(|e| e.detail).unwrap_or_default();
    Err(AppError::new(elevate::FAILED).with_detail(format!("il servizio non risponde: {detail}")))
}

/// Disinstalla ciò che ha messo l'app (non il servizio del `.deb`). Chiavi e gruppo restano.
pub async fn uninstall(vpnd: &dyn VpnService) -> AppResult<ServiceStatus> {
    let _busy = busy::BusyGuard::take()?;
    platform::uninstall().await?;
    Ok(status(vpnd).await)
}

/// Linux: riapre l'app col gruppo nuovo. Chi chiama poi chiude questa istanza.
pub fn relaunch() -> AppResult<()> {
    #[cfg(target_os = "linux")]
    return linux::relaunch();
    #[cfg(not(target_os = "linux"))]
    Err(AppError::new(elevate::UNSUPPORTED))
}

#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "macos")]
use macos as platform;

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod platform {
    use super::*;

    pub async fn install(_binary: &std::path::Path, _user: &str) -> AppResult<()> {
        Err(AppError::new(elevate::UNSUPPORTED).with_detail("il servizio lo installa l'installer"))
    }

    pub async fn uninstall() -> AppResult<()> {
        Err(AppError::new(elevate::UNSUPPORTED).with_detail("il servizio lo rimuove il disinstallatore"))
    }
}
