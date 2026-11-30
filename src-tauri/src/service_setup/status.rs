//! Stato del servizio visto dall'app: da `daemon.hello` e da cosa c'è su questo PC a
//! «pronto / mancante / da aggiornare / rientra / errore». Logica pura, senza I/O.

use serde::Serialize;

use super::version::older;
use crate::error::{codes, AppError, AppResult};
use crate::vpnd::ServiceInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Health {
    Ready,
    /// Il servizio non risponde: non installato o fermo.
    Missing,
    /// Risponde, ma è più vecchio del servizio portato dall'app (o con altro protocollo).
    Outdated,
    /// L'utente non è nel gruppo `zycon-vpn`: l'installazione lo aggiunge.
    NoAccess,
    /// L'utente è nel gruppo ma la sessione non lo sa ancora (serve un nuovo accesso).
    Relogin,
    Error,
}

/// Cosa c'è su questo PC (vedi `probe`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Probe {
    /// Versione del `zycon-vpnd` dentro l'app (`zycon-vpnd --version`).
    pub bundled: Option<String>,
    /// pkexec (Linux) o osascript (macOS) disponibili.
    pub can_elevate: bool,
    /// Installato dall'app (non dal pacchetto): si può disinstallare da qui.
    pub self_installed: bool,
    /// L'utente è fra i membri del gruppo nel database del sistema.
    pub member: bool,
    /// Si può riaprire l'app col gruppo nuovo senza uscire dalla sessione (`sg`, Linux).
    pub can_relaunch: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServiceStatus {
    pub state: Health,
    pub installed: Option<String>,
    pub bundled: Option<String>,
    pub can_install: bool,
    pub can_uninstall: bool,
    pub can_relaunch: bool,
    pub error: Option<AppError>,
}

const NO_ACCESS: &[&str] = &["service_permission", "not_authorized"];

pub fn evaluate(hello: &AppResult<ServiceInfo>, probe: &Probe) -> ServiceStatus {
    let (state, installed, error) = match hello {
        Ok(info) => {
            let behind = probe.bundled.as_deref().is_some_and(|b| older(&info.version, b));
            let state = if info.protocol != shared_proto::PROTOCOL_VERSION || behind {
                Health::Outdated
            } else {
                Health::Ready
            };
            (state, Some(info.version.clone()), None)
        }
        Err(e) => {
            let state = match e.code.as_str() {
                codes::SERVICE_UNAVAILABLE => Health::Missing,
                "protocol_mismatch" => Health::Outdated,
                c if NO_ACCESS.contains(&c) && probe.member => Health::Relogin,
                c if NO_ACCESS.contains(&c) => Health::NoAccess,
                _ => Health::Error,
            };
            (state, None, Some(e.clone()))
        }
    };
    let can_install = probe.bundled.is_some() && probe.can_elevate;
    ServiceStatus {
        state,
        installed,
        bundled: probe.bundled.clone(),
        can_install,
        can_uninstall: probe.self_installed && probe.can_elevate,
        can_relaunch: state == Health::Relogin && probe.can_relaunch,
        error,
    }
}
