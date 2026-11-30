//! Formati del canale `/api/vpn/` del backend Zycon.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VpnUser {
    pub id: u64,
    pub username: String,
    #[serde(default)]
    pub full_name: String,
    #[serde(default)]
    pub company_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VpnProject {
    pub id: u64,
    pub uuid: String,
    pub identifier: String,
    pub position: Option<String>,
    #[serde(default)]
    pub company_name: String,
    pub vpn_server_endpoint: Option<String>,
    pub vpn_server_port: Option<u32>,
    pub vpn_server_network: Option<String>,
    #[serde(default)]
    pub vpn_server_created: bool,
    #[serde(default)]
    pub connections_count: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VpnConnection {
    pub id: u64,
    pub uuid: String,
    pub identifier: String,
    pub registration_number: Option<String>,
    pub vpn_client_ip_address: Option<String>,
    pub connection_type: Option<String>,
    #[serde(default)]
    pub connection_enabled: bool,
    #[serde(default)]
    pub has_config: bool,
    #[serde(default)]
    pub is_host: bool,
    #[serde(default)]
    pub is_guest: bool,
    /// Valorizzato dal backend solo per le connessioni
    /// proprie. `None` = campo assente (server non aggiornato: dispositivo ignoto),
    /// `Some(None)` = connessione non propria.
    #[serde(default, deserialize_with = "present")]
    pub client_public_key: Option<Option<String>>,
    #[serde(default)]
    pub user_key_id: Option<u64>,
}

/// Distingue il campo assente (`None`) dal campo `null` (`Some(None)`).
fn present<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VpnUserKey {
    pub id: u64,
    pub description: Option<String>,
    pub key: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VpnConfig {
    pub config: String,
}

/// Provider OAuth attivi (`GET /api/vpn/auth/providers/`, come per le PWA).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Providers {
    #[serde(default)]
    pub google: bool,
    #[serde(default)]
    pub microsoft: bool,
}

/// Stato visto dal cloud (`GET /api/vpn/projects/{id}/connections/status/`, Fase 1-2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerConnectionStatus {
    #[serde(alias = "connection_id")]
    pub id: u64,
    #[serde(default)]
    pub is_connected: bool,
    #[serde(default)]
    pub latest_handshake: Option<String>,
    /// Il peer è nella configurazione del server.
    #[serde(default)]
    pub on_server: Option<bool>,
    #[serde(default, rename = "transfer_rx_bytes")]
    pub rx_bytes: Option<u64>,
    #[serde(default, rename = "transfer_tx_bytes")]
    pub tx_bytes: Option<u64>,
}

/// Risposta di login: token subito (2FA non dovuta) oppure richiesta del codice.
#[derive(Debug, Clone, Deserialize)]
pub struct LoginReply {
    #[serde(default)]
    pub access: Option<String>,
    #[serde(default)]
    pub refresh: Option<String>,
    #[serde(default)]
    pub otp_required: bool,
}
