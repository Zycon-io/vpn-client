//! Token nel portachiavi del sistema tramite `keyring`.
//!
//! Linux: Secret Service (GNOME Keyring, KWallet, KeePassXC) via D-Bus con
//! sessione cifrata. Il crate non ha ripieghi: senza servizio `Entry::new`
//! fallisce con `NoDefaultStore` e qui si rifiuta il portachiavi (nessun file in
//! chiaro, a differenza del `basic_text` di Chromium/Electron).

use keyring::{Entry, Error as KeyringError};

use super::{TokenStore, Tokens};
use crate::error::{codes, AppError, AppResult};

const SERVICE: &str = "io.zycon.vpn";
const PROBE_USER: &str = "zycon-vpn-probe";

pub struct KeyringStore;

impl KeyringStore {
    /// Verifica che il portachiavi accetti scrittura, lettura e cancellazione.
    pub fn probe() -> Result<Self, String> {
        Entry::store_status().as_ref().map_err(|e| e.to_string())?;
        let entry = Entry::new(SERVICE, PROBE_USER).map_err(|e| e.to_string())?;
        entry.set_password("ok").map_err(|e| e.to_string())?;
        let read = entry.get_password().map_err(|e| e.to_string())?;
        let _ = entry.delete_credential();
        if read == "ok" {
            Ok(Self)
        } else {
            Err("il portachiavi ha restituito un valore diverso".into())
        }
    }

    fn entry(origin: &str) -> AppResult<Entry> {
        Entry::new(SERVICE, origin).map_err(map_err)
    }
}

fn map_err(e: KeyringError) -> AppError {
    AppError::new(codes::KEYRING_UNAVAILABLE).with_detail(e.to_string())
}

impl TokenStore for KeyringStore {
    fn load(&self, origin: &str) -> AppResult<Option<Tokens>> {
        match Self::entry(origin)?.get_password() {
            Ok(json) => Ok(serde_json::from_str(&json).ok()),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(e) => Err(map_err(e)),
        }
    }

    fn save(&self, origin: &str, tokens: &Tokens) -> AppResult<()> {
        let mut json = serde_json::to_string(tokens)
            .map_err(|e| AppError::new(codes::INTERNAL).with_detail(e.to_string()))?;
        let result = Self::entry(origin)?.set_password(&json).map_err(map_err);
        zeroize::Zeroize::zeroize(&mut json);
        result
    }

    fn clear(&self, origin: &str) -> AppResult<()> {
        match Self::entry(origin)?.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
            Err(e) => Err(map_err(e)),
        }
    }

    fn persistent(&self) -> bool {
        true
    }
}
