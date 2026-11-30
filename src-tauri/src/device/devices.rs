//! Elenco dei dispositivi, revoca e importazione di una chiave.

use zeroize::Zeroizing;

use super::registry::{record, DeviceManager, DeviceStatus, DeviceView};
use crate::error::{codes, AppError, AppResult};
use crate::settings::DeviceRecord;

impl DeviceManager {
    pub async fn list(&self, account: &str) -> AppResult<Vec<DeviceView>> {
        let local = self.vpnd.identity_get(account).await.ok().flatten();
        let keys = self.api.keys().await?;
        Ok(keys
            .into_iter()
            .map(|k| DeviceView {
                this_device: local.as_deref() == Some(k.key.trim()),
                name: k.description.clone().unwrap_or_default(),
                id: k.id,
                public_key: k.key,
                created_at: k.created_at,
            })
            .collect())
    }

    /// Revoca un dispositivo sul server; se è questo PC, il servizio dimentica la chiave.
    pub async fn revoke(&self, account: &str, key_id: u64) -> AppResult<()> {
        let this = self.list(account).await?.into_iter().any(|d| d.id == key_id && d.this_device);
        self.api.delete_key(key_id).await.map_err(|e| {
            if e.is_not_found() { AppError::new(codes::FEATURE_UNAVAILABLE).with_status(404) } else { e }
        })?;
        if this {
            self.vpnd.identity_forget(account).await?;
            self.settings.update(|s| { s.devices.remove(account); })?;
        }
        Ok(())
    }

    /// Importazione (PC reinstallato): solo se questo PC non ha già una chiave valida.
    /// Il servizio calcola la pubblica; se non è fra le chiavi dell'utente la dimentica.
    pub async fn import(&self, account: &str, private_key: Zeroizing<String>) -> AppResult<DeviceRecord> {
        if let DeviceStatus::Ready { .. } = self.status(account).await? {
            return Err(AppError::new(codes::DEVICE_ALREADY_READY));
        }
        let public_key = self.vpnd.identity_import(account, private_key).await?;
        let keys = self.api.keys().await?;
        let Some(key) = keys.iter().find(|k| k.key.trim() == public_key) else {
            self.vpnd.identity_forget(account).await?;
            return Err(AppError::new(codes::IMPORT_KEY_UNKNOWN));
        };
        let device = record(key, &public_key, None);
        self.remember(account, &device)?;
        Ok(device)
    }
}
