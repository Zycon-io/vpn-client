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
}
