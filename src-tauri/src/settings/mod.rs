//! Impostazioni non segrete (server, lingua, tema, dispositivi registrati,
//! ultima connessione) in `settings.json` nella cartella dell'app, 0600 su Unix.
//! Token e chiavi private non passano mai di qui.

mod file;

pub use file::SettingsStore;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::api::server_url::DEFAULT_SERVER;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub server_url: String,
    /// `system`, `it` o `en`.
    pub language: String,
    /// `system`, `light` o `dark`.
    pub theme: String,
    /// Chiave registrata da questo PC, per `account` (`host#user-id`).
    pub devices: BTreeMap<String, DeviceRecord>,
    pub last_connection: Option<LastConnection>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            server_url: DEFAULT_SERVER.to_owned(),
            language: "system".to_owned(),
            theme: "system".to_owned(),
            devices: BTreeMap::new(),
            last_connection: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceRecord {
    pub name: String,
    pub public_key: String,
    pub user_key_id: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LastConnection {
    pub account: String,
    pub project_id: u64,
    pub project_name: String,
    pub connection_id: u64,
    pub connection_name: String,
}

pub fn valid_language(lang: &str) -> bool {
    matches!(lang, "system" | "it" | "en")
}

pub fn valid_theme(theme: &str) -> bool {
    matches!(theme, "system" | "light" | "dark")
}
