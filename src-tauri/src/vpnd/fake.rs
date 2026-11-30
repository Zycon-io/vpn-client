//! Servizio finto in memoria per i test della logica dispositivo/tunnel.

use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use zeroize::Zeroizing;

use super::{ServiceInfo, TunnelState, TunnelStatus, VpnService};
use crate::error::{AppError, AppResult};

#[derive(Default)]
pub struct FakeService {
    pub identities: Mutex<HashMap<String, String>>,
    pub tunnel: Mutex<Option<(String, u64, String)>>,
    pub next_key: Mutex<u32>,
    /// Privata → pubblica per `identity.import` (la derivazione è del servizio vero).
    pub imports: Mutex<HashMap<String, String>>,
    /// Codice d'errore con cui `tunnel.up` fallisce (es. `tunnel_failed`).
    pub fail_up: Mutex<Option<&'static str>>,
    /// Reti che il servizio dice di non aver instradato (coincidono con la LAN).
    pub skipped_routes: Mutex<Vec<String>>,
}

impl FakeService {
    pub fn with_identity(account: &str, public_key: &str) -> Self {
        let svc = Self::default();
        svc.identities.lock().unwrap().insert(account.into(), public_key.into());
        svc
    }
}

#[async_trait]
impl VpnService for FakeService {
    async fn hello(&self) -> AppResult<ServiceInfo> {
        Ok(ServiceInfo { protocol: 1, version: "test".into(), platform: "test".into() })
    }

    async fn identity_ensure(&self, account: &str) -> AppResult<String> {
        let mut ids = self.identities.lock().unwrap();
        let mut n = self.next_key.lock().unwrap();
        Ok(ids.entry(account.into()).or_insert_with(|| { *n += 1; format!("GEN{n}") }).clone())
    }

    async fn identity_get(&self, account: &str) -> AppResult<Option<String>> {
        Ok(self.identities.lock().unwrap().get(account).cloned())
    }

    async fn identity_import(&self, account: &str, private_key: Zeroizing<String>) -> AppResult<String> {
        let public = self.imports.lock().unwrap().get(private_key.as_str()).cloned()
            .ok_or_else(|| AppError::new("bad_request"))?;
        self.identities.lock().unwrap().insert(account.into(), public.clone());
        Ok(public)
    }

    async fn identity_forget(&self, account: &str) -> AppResult<()> {
        self.identities.lock().unwrap().remove(account);
        Ok(())
    }

    async fn tunnel_up(&self, account: &str, connection_id: u64, conf: String) -> AppResult<String> {
        if !self.identities.lock().unwrap().contains_key(account) {
            return Err(AppError::new("no_identity"));
        }
        if let Some(code) = *self.fail_up.lock().unwrap() {
            return Err(AppError::new(code));
        }
        let mut t = self.tunnel.lock().unwrap();
        if t.is_some() {
            return Err(AppError::new("already_up"));
        }
        *t = Some((account.into(), connection_id, conf));
        Ok(format!("zycon{connection_id}"))
    }

    async fn tunnel_down(&self) -> AppResult<()> {
        *self.tunnel.lock().unwrap() = None;
        Ok(())
    }

    async fn tunnel_status(&self) -> AppResult<TunnelStatus> {
        Ok(match &*self.tunnel.lock().unwrap() {
            None => TunnelStatus::down(),
            Some((_, id, _)) => TunnelStatus {
                state: TunnelState::UpWaiting,
                interface: Some(format!("zycon{id}")),
                connection_id: Some(*id),
                latest_handshake_unix: None,
                rx_bytes: 0,
                tx_bytes: 0,
                endpoint: None,
                skipped_routes: self.skipped_routes.lock().unwrap().clone(),
            },
        })
    }
}
