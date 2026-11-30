//! Metodi del protocollo: nomi, parametri e risultati.

use serde::{Deserialize, Serialize};

pub const DAEMON_HELLO: &str = "daemon.hello";
pub const IDENTITY_ENSURE: &str = "identity.ensure";
pub const IDENTITY_GET: &str = "identity.get";
pub const IDENTITY_IMPORT: &str = "identity.import";
pub const IDENTITY_FORGET: &str = "identity.forget";
pub const TUNNEL_UP: &str = "tunnel.up";
pub const TUNNEL_DOWN: &str = "tunnel.down";
pub const TUNNEL_STATUS: &str = "tunnel.status";

/// Parametri e risultati vuoti: `{}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelloParams {
    pub protocol: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelloResult {
    pub protocol: u32,
    pub version: String,
    /// `linux`, `macos` o `windows`.
    pub platform: String,
}

/// Parametri di `identity.ensure`, `identity.get`, `identity.forget`.
/// `account` = `"<server-host>#<user-id>"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountParams {
    pub account: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnsureResult {
    pub public_key: String,
    pub created: bool,
}

/// Risultato di `identity.get` e `identity.import`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicKeyResult {
    pub public_key: String,
}

/// Parametri di `identity.import`. La privata non compare mai in `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportParams {
    pub account: String,
    pub private_key: String,
}

impl std::fmt::Debug for ImportParams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImportParams")
            .field("account", &self.account)
            .field("private_key", &"<nascosta>")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TunnelUpParams {
    pub account: String,
    pub connection_id: u64,
    /// Testo del `.conf` scaricato da `/api/vpn/`, con `PrivateKey = {{PRIV_KEY_PLACEHOLDER}}`.
    pub conf: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TunnelUpResult {
    pub interface: String,
}
