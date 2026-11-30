//! Il cuore dell'app senza Tauri: server, sessione, servizio, dispositivo,
//! tunnel, impostazioni. I comandi Tauri sono un sottile strato sopra questo
//! (così la logica si prova nei test con server e servizio finti).

use std::sync::{Arc, OnceLock};

use crate::api::server_url;
use crate::api::types::VpnUser;
use crate::api::ApiClient;
use crate::auth::Auth;
use crate::device::{account_id, DeviceManager};
use crate::diagnostics::Diagnostics;
use crate::error::{codes, AppError, AppResult};
use crate::secrets::TokenStore;
use crate::settings::SettingsStore;
use crate::tunnel::{Tracker, VpnSnapshot};
use crate::vpnd::VpnService;

/// Chi ascolta i cambi di stato della VPN (eventi alla UI, icona nel vassoio).
pub type Notifier = Arc<dyn Fn(&VpnSnapshot) + Send + Sync>;

pub struct AppCore {
    pub settings: Arc<SettingsStore>,
    pub api: Arc<ApiClient>,
    pub auth: Arc<Auth>,
    pub vpnd: Arc<dyn VpnService>,
    pub devices: DeviceManager,
    pub tracker: Tracker,
    pub diag: Diagnostics,
    /// Motivo per cui il portachiavi non è usabile (token solo in memoria).
    pub keyring_problem: Option<String>,
    notifier: OnceLock<Notifier>,
}

impl AppCore {
    pub fn new(
        settings: SettingsStore,
        store: Arc<dyn TokenStore>,
        vpnd: Arc<dyn VpnService>,
        keyring_problem: Option<String>,
    ) -> Self {
        let settings = Arc::new(settings);
        let saved = settings.get().server_url;
        let origin = server_url::normalize(&saved).unwrap_or_else(|_| server_url::DEFAULT_SERVER.to_owned());
        let api = Arc::new(ApiClient::new(&origin, store));
        let auth = Arc::new(Auth::new(api.clone()));
        let devices = DeviceManager { api: api.clone(), vpnd: vpnd.clone(), settings: settings.clone() };
        Self { settings, api, auth, vpnd, devices, tracker: Tracker::default(), diag: Diagnostics::default(), keyring_problem, notifier: OnceLock::new() }
    }

    pub fn set_notifier(&self, notifier: Notifier) {
        let _ = self.notifier.set(notifier);
    }

    /// Avvisa chi ascolta con lo stato attuale.
    pub fn notify(&self) {
        if let Some(n) = self.notifier.get() {
            n(&self.tracker.snapshot());
        }
    }

    pub async fn user(&self) -> AppResult<VpnUser> {
        self.auth.user().await.ok_or_else(|| AppError::new(codes::NOT_AUTHENTICATED))
    }

    /// `account` del servizio per l'utente collegato.
    pub async fn account(&self) -> AppResult<String> {
        Ok(account_id(&self.api.origin(), self.user().await?.id))
    }

    /// Cambia server: chi era collegato esce prima (i token sono per server).
    pub async fn set_server(&self, input: &str) -> AppResult<String> {
        let origin = server_url::normalize(input)?;
        if origin == self.api.origin() {
            return Ok(origin);
        }
        if self.auth.user().await.is_some() {
            self.logout(false).await?;
        }
        self.api.set_origin(&origin);
        let _ = self.api.session.load(&origin).await;
        self.settings.update(|s| s.server_url = origin.clone())?;
        self.diag.log(format!("server: {origin}"));
        Ok(origin)
    }

    /// Esce dal server. Con `forget_device` revoca anche la chiave di questo PC.
    pub async fn logout(&self, forget_device: bool) -> AppResult<()> {
        if let Ok(account) = self.account().await {
            if self.tracker.active_account().as_deref() == Some(account.as_str()) {
                let _ = self.disconnect().await;
            }
            if forget_device
                && let Some(device) = self.settings.get().devices.get(&account).cloned() {
                    match self.devices.revoke(&account, device.user_key_id).await {
                        Ok(()) => {}
                        Err(e) if e.is(codes::FEATURE_UNAVAILABLE) => {
                            self.vpnd.identity_forget(&account).await?;
                            self.settings.update(|s| { s.devices.remove(&account); })?;
                        }
                        Err(e) => return Err(e),
                    }
                }
        }
        self.auth.logout().await?;
        self.diag.log("uscita");
        Ok(())
    }
}
