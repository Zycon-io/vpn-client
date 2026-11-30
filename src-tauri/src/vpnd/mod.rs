//! Il servizio privilegiato `zycon-vpnd` visto dall'app: un'interfaccia
//! asincrona (sostituibile nei test) sopra il client di `shared-proto`.

mod proto;

pub use proto::ProtoService;
pub use shared_proto::{TunnelState, TunnelStatus};

use async_trait::async_trait;
use serde::Serialize;
use zeroize::Zeroizing;

use crate::error::AppResult;

#[derive(Debug, Clone, Serialize)]
pub struct ServiceInfo {
    pub protocol: u32,
    pub version: String,
    pub platform: String,
}

#[async_trait]
pub trait VpnService: Send + Sync {
    async fn hello(&self) -> AppResult<ServiceInfo>;
    /// Chiave pubblica dell'account, generata dal servizio se manca.
    async fn identity_ensure(&self, account: &str) -> AppResult<String>;
    /// `None` se il servizio non ha ancora una chiave per l'account.
    async fn identity_get(&self, account: &str) -> AppResult<Option<String>>;
    async fn identity_import(&self, account: &str, private_key: Zeroizing<String>) -> AppResult<String>;
    async fn identity_forget(&self, account: &str) -> AppResult<()>;
    async fn tunnel_up(&self, account: &str, connection_id: u64, conf: String) -> AppResult<String>;
    async fn tunnel_down(&self) -> AppResult<()>;
    async fn tunnel_status(&self) -> AppResult<TunnelStatus>;
}

#[cfg(test)]
pub mod fake;
