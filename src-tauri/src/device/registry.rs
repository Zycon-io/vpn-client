//! Stato, configurazione, revoca e importazione della chiave del dispositivo.

use std::sync::Arc;

use serde::Serialize;

use crate::api::types::VpnUserKey;
use crate::api::ApiClient;
use crate::error::{codes, AppError, AppResult};
use crate::settings::{DeviceRecord, SettingsStore};
use crate::vpnd::VpnService;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum DeviceStatus {
    Ready { device: DeviceRecord },
    /// Il servizio non ha una chiave per l'account, o non è registrata.
    NeedsSetup { suggested_name: String },
    /// La chiave di questo PC non è più fra quelle dell'utente (revocata altrove).
    Revoked { device: DeviceRecord },
}

/// Una chiave dell'utente nella lista dei dispositivi.
#[derive(Debug, Clone, Serialize)]
pub struct DeviceView {
    pub id: u64,
    pub name: String,
    pub public_key: String,
    pub created_at: String,
    pub this_device: bool,
}

pub struct DeviceManager {
    pub api: Arc<ApiClient>,
    pub vpnd: Arc<dyn VpnService>,
    pub settings: Arc<SettingsStore>,
}

impl DeviceManager {
    pub async fn status(&self, account: &str) -> AppResult<DeviceStatus> {
        let suggested_name = super::default_device_name();
        let Some(public_key) = self.vpnd.identity_get(account).await? else {
            return Ok(DeviceStatus::NeedsSetup { suggested_name });
        };
        let keys = self.api.keys().await?;
        let saved = self.settings.get().devices.get(account).cloned();
        match keys.iter().find(|k| k.key.trim() == public_key) {
            Some(key) => {
                let device = record(key, &public_key, saved.as_ref().map(|d| d.name.clone()));
                self.remember(account, &device)?;
                Ok(DeviceStatus::Ready { device })
            }
            None => match saved.filter(|d| d.public_key == public_key) {
                Some(device) => Ok(DeviceStatus::Revoked { device }),
                None => Ok(DeviceStatus::NeedsSetup { suggested_name }),
            },
        }
    }

    /// Chiave dal servizio (nuova se revocata), poi registrazione col nome del PC.
    pub async fn setup(&self, account: &str, name: &str) -> AppResult<DeviceRecord> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 100 {
            return Err(AppError::new(codes::INVALID_INPUT));
        }
        if let DeviceStatus::Revoked { .. } = self.status(account).await? {
            self.vpnd.identity_forget(account).await?;
        }
        let (key, public_key) = match self.register(account, name).await {
            // La pubblica è già di un altro utente (409): coppia nuova e un secondo tentativo.
            Err(e) if e.is("key_in_use") => {
                self.vpnd.identity_forget(account).await?;
                self.register(account, name).await?
            }
            other => other?,
        };
        let device = record(&key, &public_key, Some(name.to_owned()));
        self.remember(account, &device)?;
        Ok(device)
    }

    async fn register(&self, account: &str, name: &str) -> AppResult<(VpnUserKey, String)> {
        let public_key = self.vpnd.identity_ensure(account).await?;
        let keys = self.api.keys().await?;
        let key = match keys.into_iter().find(|k| k.key.trim() == public_key) {
            Some(existing) => existing,
            None => self.api.create_key(&public_key, name).await?,
        };
        Ok((key, public_key))
    }

    pub(super) fn remember(&self, account: &str, device: &DeviceRecord) -> AppResult<()> {
        if self.settings.get().devices.get(account) != Some(device) {
            self.settings.update(|s| { s.devices.insert(account.to_owned(), device.clone()); })?;
        }
        Ok(())
    }
}

pub(super) fn record(key: &VpnUserKey, public_key: &str, name: Option<String>) -> DeviceRecord {
    // Il nome del server vince: l'utente può averlo cambiato dal pannello.
    let server = key.description.clone().filter(|d| !d.trim().is_empty());
    let name = server.or(name).unwrap_or_default();
    DeviceRecord { name, public_key: public_key.to_owned(), user_key_id: key.id }
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
