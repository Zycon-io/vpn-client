//! Stato del tunnel (`tunnel.status`).

use serde::{Deserialize, Serialize};

use crate::HANDSHAKE_FRESH_SECS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunnelState {
    /// Nessun tunnel attivo.
    Down,
    /// Tunnel alzato, nessun handshake negli ultimi [`HANDSHAKE_FRESH_SECS`] secondi.
    UpWaiting,
    /// Tunnel alzato con handshake recente.
    UpConnected,
}

impl TunnelState {
    /// Stato di un tunnel alzato dato l'ultimo handshake (secondi Unix) e l'ora attuale.
    pub fn from_handshake(latest_handshake_unix: Option<u64>, now_unix: u64) -> Self {
        match latest_handshake_unix {
            Some(t) if t > 0 && now_unix.saturating_sub(t) <= HANDSHAKE_FRESH_SECS => {
                Self::UpConnected
            }
            _ => Self::UpWaiting,
        }
    }
}

/// Risultato di `tunnel.status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TunnelStatus {
    pub state: TunnelState,
    pub interface: Option<String>,
    pub connection_id: Option<u64>,
    pub latest_handshake_unix: Option<u64>,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub endpoint: Option<String>,
    /// Reti del `.conf` (`a.b.c.d/n`) non instradate nel tunnel perché coincidono con una rete
    /// collegata direttamente al computer (es. la LAN del Wi-Fi). Campo aggiunto dopo la prima
    /// versione: assente nel JSON = nessuna, e non si scrive se vuoto (compatibile nei due sensi).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped_routes: Vec<String>,
}

impl TunnelStatus {
    pub fn down() -> Self {
        Self {
            state: TunnelState::Down,
            interface: None,
            connection_id: None,
            latest_handshake_unix: None,
            rx_bytes: 0,
            tx_bytes: 0,
            endpoint: None,
            skipped_routes: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soglia_handshake() {
        assert_eq!(TunnelState::from_handshake(None, 1000), TunnelState::UpWaiting);
        assert_eq!(TunnelState::from_handshake(Some(0), 1000), TunnelState::UpWaiting);
        assert_eq!(TunnelState::from_handshake(Some(820), 1000), TunnelState::UpConnected);
        assert_eq!(TunnelState::from_handshake(Some(819), 1000), TunnelState::UpWaiting);
        assert_eq!(TunnelState::from_handshake(Some(1005), 1000), TunnelState::UpConnected);
    }

    #[test]
    fn serializza_snake_case() {
        let json = serde_json::to_string(&TunnelStatus::down()).unwrap();
        assert!(json.contains(r#""state":"down""#), "{json}");
        let s: TunnelState = serde_json::from_str(r#""up_connected""#).unwrap();
        assert_eq!(s, TunnelState::UpConnected);
    }

    #[test]
    fn reti_saltate_compatibili_con_la_versione_precedente() {
        let old = r#"{"state":"up_waiting","interface":"zycon7","connection_id":7,
            "latest_handshake_unix":null,"rx_bytes":0,"tx_bytes":0,"endpoint":null}"#;
        let st: TunnelStatus = serde_json::from_str(old).unwrap();
        assert!(st.skipped_routes.is_empty());
        assert!(!serde_json::to_string(&st).unwrap().contains("skipped_routes"));
        let st = TunnelStatus { skipped_routes: vec!["192.168.1.0/24".into()], ..st };
        let json = serde_json::to_string(&st).unwrap();
        assert!(json.contains(r#""skipped_routes":["192.168.1.0/24"]"#), "{json}");
        assert_eq!(serde_json::from_str::<TunnelStatus>(&json).unwrap(), st);
    }
}
