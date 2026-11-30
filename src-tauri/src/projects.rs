//! Progetti e connessioni per la UI, con il riconoscimento del dispositivo.

use serde::Serialize;

use crate::api::types::{VpnConnection, VpnProject};
use crate::core::AppCore;
use crate::device::{ownership, Ownership};
use crate::error::{codes, AppError, AppResult};

#[derive(Debug, Clone, Serialize)]
pub struct ConnectionView {
    #[serde(flatten)]
    pub connection: VpnConnection,
    pub ownership: Ownership,
    pub can_connect: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConnectionsPage {
    pub connections: Vec<ConnectionView>,
    /// Il server non dice di quale chiave sono le connessioni (backend vecchio).
    pub ownership_unknown: bool,
}

impl AppCore {
    pub async fn projects(&self) -> AppResult<Vec<VpnProject>> {
        self.api.projects().await
    }

    pub async fn connections(&self, project_id: u64) -> AppResult<ConnectionsPage> {
        let account = self.account().await?;
        let local = self.vpnd.identity_get(&account).await.ok().flatten();
        let list = self.api.connections(project_id).await?;
        let connections: Vec<ConnectionView> = list
            .into_iter()
            .map(|c| {
                let ownership = ownership(&c, local.as_deref());
                let usable = matches!(ownership, Ownership::ThisDevice | Ownership::Unknown);
                let can_connect = usable && c.has_config && c.connection_enabled && local.is_some();
                ConnectionView { connection: c, ownership, can_connect }
            })
            .collect();
        let ownership_unknown = connections.iter().any(|c| c.ownership == Ownership::Unknown);
        Ok(ConnectionsPage { connections, ownership_unknown })
    }

    /// Nuova connessione: sempre con la chiave di questo PC.
    pub async fn create_connection(&self, project_id: u64, name: &str) -> AppResult<VpnConnection> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 100 {
            return Err(AppError::new(codes::INVALID_INPUT));
        }
        let account = self.account().await?;
        let device = self.settings.get().devices.get(&account).cloned()
            .ok_or_else(|| AppError::new(codes::DEVICE_NOT_READY))?;
        let created = self.api.create_connection(project_id, name, device.user_key_id).await?;
        self.diag.log(format!("connessione {} creata nel progetto {project_id}", created.id));
        Ok(created)
    }
}

#[cfg(test)]
#[path = "core_tests.rs"]
mod tests;
