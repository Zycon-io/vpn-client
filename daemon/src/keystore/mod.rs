//! Custodia delle chiavi private: una per (utente del sistema, account).
//!
//! Percorso: `<stato>/keys/<utente>/<sha256(account)>.key`, dove `<utente>` è l'uid
//! (Unix) o il SID (Windows) di chi ha creato la chiave.
//! - Unix: file 0600 in cartelle 0700 di root, contenuto = privata in base64.
//! - Windows: cartella con ACL solo SYSTEM e Administrators, contenuto cifrato con DPAPI
//!   in ambito macchina.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;
#[cfg(unix)]
use unix as platform;
#[cfg(windows)]
use windows as platform;

use std::io;
use std::path::{Path, PathBuf};

use defguard_wireguard_rs::key::Key;
use sha2::{Digest, Sha256};

pub struct KeyStore {
    keys_dir: PathBuf,
}

impl KeyStore {
    /// Prepara `<state_dir>/keys` con i permessi giusti.
    pub fn open(state_dir: &Path) -> io::Result<Self> {
        platform::secure_dir(state_dir)?;
        let keys_dir = state_dir.join("keys");
        platform::secure_dir(&keys_dir)?;
        Ok(Self { keys_dir })
    }

    fn path(&self, owner: &str, account: &str) -> io::Result<PathBuf> {
        if owner.is_empty() || !owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "utente non valido"));
        }
        let digest = Sha256::digest(account.as_bytes());
        let name: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        Ok(self.keys_dir.join(owner).join(format!("{name}.key")))
    }

    pub fn load(&self, owner: &str, account: &str) -> io::Result<Option<Key>> {
        let path = self.path(owner, account)?;
        let Some(secret) = platform::read_secret(&path)? else {
            return Ok(None);
        };
        let text = String::from_utf8(secret).map_err(|_| corrupt(&path))?;
        Key::try_from(text.trim()).map(Some).map_err(|_| corrupt(&path))
    }

    pub fn save(&self, owner: &str, account: &str, key: &Key) -> io::Result<()> {
        let path = self.path(owner, account)?;
        if let Some(dir) = path.parent() {
            platform::secure_dir(dir)?;
        }
        platform::write_secret(&path, format!("{key}\n").as_bytes())
    }

    /// `true` se la chiave c'era.
    pub fn delete(&self, owner: &str, account: &str) -> io::Result<bool> {
        match std::fs::remove_file(self.path(owner, account)?) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }
}

fn corrupt(path: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("chiave illeggibile: {}", path.display()))
}

#[cfg(all(test, unix))]
mod tests;
#[cfg(all(test, windows))]
mod tests_windows;
