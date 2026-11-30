//! Ciò che l'app sa del tunnel fra un controllo e l'altro.

use std::sync::Mutex;

use super::{ActiveConnection, Phase, VpnSnapshot};
use crate::error::AppError;
use crate::vpnd::{TunnelState, TunnelStatus};

#[derive(Default)]
struct Inner {
    busy: Option<Phase>,
    active: Option<ActiveConnection>,
    status: Option<TunnelStatus>,
    service_error: Option<AppError>,
    server_connected: Option<bool>,
    /// `Some(false)` dopo un 404: il backend non ha l'endpoint di stato.
    status_endpoint: Option<bool>,
}

#[derive(Default)]
pub struct Tracker {
    inner: Mutex<Inner>,
}

impl Tracker {
    pub fn set_busy(&self, phase: Option<Phase>) {
        self.inner.lock().unwrap().busy = phase;
    }

    pub fn is_busy(&self) -> bool {
        self.inner.lock().unwrap().busy.is_some()
    }

    pub fn set_active(&self, active: Option<ActiveConnection>) {
        let mut inner = self.inner.lock().unwrap();
        inner.active = active;
        inner.server_connected = None;
    }

    pub fn active(&self) -> Option<ActiveConnection> {
        self.inner.lock().unwrap().active.clone()
    }

    pub fn active_account(&self) -> Option<String> {
        self.active().map(|a| a.account)
    }

    pub fn set_status(&self, status: Result<TunnelStatus, AppError>) {
        let mut inner = self.inner.lock().unwrap();
        match status {
            Ok(s) => {
                if s.state == TunnelState::Down {
                    inner.server_connected = None;
                }
                inner.status = Some(s);
                inner.service_error = None;
            }
            Err(e) => {
                inner.status = None;
                inner.service_error = Some(e);
            }
        }
    }

    pub fn set_server_connected(&self, value: Option<bool>, endpoint_available: bool) {
        let mut inner = self.inner.lock().unwrap();
        inner.server_connected = value;
        inner.status_endpoint = Some(endpoint_available);
    }

    pub fn status_endpoint_known_missing(&self) -> bool {
        self.inner.lock().unwrap().status_endpoint == Some(false)
    }

    pub fn snapshot(&self) -> VpnSnapshot {
        let inner = self.inner.lock().unwrap();
        let status = inner.status.clone().unwrap_or_else(TunnelStatus::down);
        let phase = match (inner.busy, &inner.service_error, status.state) {
            (Some(busy), _, _) => busy,
            (None, Some(_), _) => Phase::ServiceUnavailable,
            (None, None, TunnelState::Down) => Phase::Down,
            (None, None, TunnelState::UpWaiting) => Phase::Waiting,
            (None, None, TunnelState::UpConnected) => Phase::Connected,
        };
        let active = inner.active.clone()
            .filter(|a| inner.busy.is_some() || Some(a.connection_id) == status.connection_id);
        VpnSnapshot {
            phase,
            active,
            connection_id: status.connection_id,
            interface: status.interface,
            latest_handshake_unix: status.latest_handshake_unix,
            rx_bytes: status.rx_bytes,
            tx_bytes: status.tx_bytes,
            endpoint: status.endpoint,
            skipped_routes: status.skipped_routes,
            server_connected: inner.server_connected,
            error: inner.service_error.clone(),
        }
    }
}
