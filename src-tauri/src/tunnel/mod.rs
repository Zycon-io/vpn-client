//! Stato della VPN mostrato all'utente: fase (dal servizio, più le
//! transizioni in corso), connessione attiva, traffico, vista del cloud.

mod connect;
mod tracker;

pub use tracker::Tracker;

use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Down,
    Connecting,
    /// Tunnel alzato, nessun handshake recente: il server non risponde ancora.
    Waiting,
    Connected,
    Disconnecting,
    /// Il servizio `zycon-vpnd` non risponde (non installato o fermo).
    ServiceUnavailable,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ActiveConnection {
    pub account: String,
    pub project_id: u64,
    pub project_name: String,
    pub connection_id: u64,
    pub connection_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VpnSnapshot {
    pub phase: Phase,
    pub active: Option<ActiveConnection>,
    /// Connessione che il servizio dice attiva (anche se non la conosciamo).
    pub connection_id: Option<u64>,
    pub interface: Option<String>,
    pub latest_handshake_unix: Option<u64>,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub endpoint: Option<String>,
    /// Reti del progetto non instradate perché coincidono con la rete locale.
    pub skipped_routes: Vec<String>,
    /// Il cloud vede il peer collegato (`None` = endpoint di stato non disponibile).
    pub server_connected: Option<bool>,
    pub error: Option<AppError>,
}
