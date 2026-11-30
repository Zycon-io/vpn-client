//! Connetti / disconnetti / aggiorna lo stato.
//!
//! Connettere: chiave di questo PC dal servizio, la connessione deve usarla
//! (altrimenti è «di un altro dispositivo»), `.conf` dal server così com'è
//! (col segnaposto: lo sostituisce il servizio), `tunnel.up`.

use super::{ActiveConnection, Phase};
use crate::core::AppCore;
use crate::device::{ownership, Ownership};
use crate::error::{codes, AppError, AppResult};
use crate::settings::LastConnection;
use crate::vpnd::TunnelState;

impl AppCore {
    pub async fn connect(&self, project_id: u64, connection_id: u64) -> AppResult<()> {
        if self.tracker.is_busy() {
            return Err(AppError::new("busy"));
        }
        self.tracker.set_busy(Some(Phase::Connecting));
        self.notify();
        let result = self.connect_inner(project_id, connection_id).await;
        self.tracker.set_busy(None);
        self.refresh_status().await;
        // Fallito dopo aver scelto la connessione (es. `tunnel.up` rifiutato): se il
        // servizio non la tiene su, non è attiva.
        if result.is_err() && self.tracker.snapshot().connection_id != Some(connection_id) {
            self.tracker.set_active(None);
        }
        match &result {
            Ok(()) => self.diag.log(format!("connessione {connection_id} alzata")),
            Err(e) => self.diag.log(format!("connessione {connection_id} non riuscita: {}", e.code)),
        }
        self.notify();
        result
    }

    async fn connect_inner(&self, project_id: u64, connection_id: u64) -> AppResult<()> {
        let account = self.account().await?;
        let local = self.vpnd.identity_get(&account).await?
            .ok_or_else(|| AppError::new(codes::DEVICE_NOT_READY))?;
        let projects = self.api.projects().await?;
        let project = projects.iter().find(|p| p.id == project_id)
            .ok_or_else(|| AppError::new("not_found").with_status(404))?;
        let connections = self.api.connections(project_id).await?;
        let conn = connections.iter().find(|c| c.id == connection_id)
            .ok_or_else(|| AppError::new("not_found").with_status(404))?;
        match ownership(conn, Some(&local)) {
            Ownership::OtherDevice => return Err(AppError::new(codes::OTHER_DEVICE)),
            Ownership::NotMine => return Err(AppError::new("connection_forbidden")),
            Ownership::ThisDevice | Ownership::Unknown => {}
        }
        if !conn.connection_enabled {
            return Err(AppError::new("connection_forbidden"));
        }
        let conf = self.api.connection_config(project_id, connection_id).await?.config;
        let active = ActiveConnection {
            account: account.clone(),
            project_id,
            project_name: project.identifier.clone(),
            connection_id,
            connection_name: conn.identifier.clone(),
        };
        self.tracker.set_active(Some(active.clone()));
        let current = self.vpnd.tunnel_status().await?;
        if current.state != TunnelState::Down {
            if current.connection_id == Some(connection_id) {
                return Ok(());
            }
            self.vpnd.tunnel_down().await?;
        }
        self.vpnd.tunnel_up(&account, connection_id, conf).await?;
        self.settings.update(|s| s.last_connection = Some(LastConnection {
            account: active.account, project_id, project_name: active.project_name,
            connection_id, connection_name: active.connection_name,
        }))?;
        Ok(())
    }

    pub async fn disconnect(&self) -> AppResult<()> {
        self.tracker.set_busy(Some(Phase::Disconnecting));
        self.notify();
        let result = self.vpnd.tunnel_down().await;
        self.tracker.set_busy(None);
        if result.is_ok() {
            self.tracker.set_active(None);
            self.diag.log("tunnel abbassato");
        }
        self.refresh_status().await;
        self.notify();
        result
    }

    /// Legge `tunnel.status`; dopo un riavvio dell'app ricostruisce la connessione attiva.
    pub async fn refresh_status(&self) {
        let status = self.vpnd.tunnel_status().await;
        if let Ok(s) = &status
            && self.tracker.active().is_none() && s.state != TunnelState::Down {
                let last = self.settings.get().last_connection.filter(|l| Some(l.connection_id) == s.connection_id);
                self.tracker.set_active(last.map(|l| ActiveConnection {
                    account: l.account, project_id: l.project_id, project_name: l.project_name,
                    connection_id: l.connection_id, connection_name: l.connection_name,
                }));
            }
        self.tracker.set_status(status);
    }

    /// Chiede al cloud se vede il peer (endpoint della Fase 1-2, se c'è).
    pub async fn refresh_server_status(&self) {
        let Some(active) = self.tracker.active() else { return };
        if self.tracker.status_endpoint_known_missing() || self.auth.user().await.is_none() {
            return;
        }
        match self.api.connections_status(active.project_id).await {
            Ok(Some(list)) => {
                let seen = list.iter().find(|s| s.id == active.connection_id).map(|s| s.is_connected);
                self.tracker.set_server_connected(seen, true);
            }
            Ok(None) => self.tracker.set_server_connected(None, false),
            Err(_) => {}
        }
    }
}
