//! Dove stanno i JWT: il portachiavi del sistema (Keychain, Credential Manager,
//! Secret Service). Mai un file: se il portachiavi non c'è, i token restano in
//! memoria per la sola sessione e l'interfaccia lo dice.

mod keyring_store;
mod memory;

pub use keyring_store::KeyringStore;
pub use memory::MemoryStore;

use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::error::AppResult;

/// Coppia di token del canale VPN. Azzerata in memoria quando viene rilasciata.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
}

impl std::fmt::Debug for Tokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Tokens(<nascosti>)")
    }
}

/// Custodia dei token, una voce per server (`origin`).
pub trait TokenStore: Send + Sync {
    fn load(&self, origin: &str) -> AppResult<Option<Tokens>>;
    fn save(&self, origin: &str, tokens: &Tokens) -> AppResult<()>;
    fn clear(&self, origin: &str) -> AppResult<()>;
    /// `true` se i token sopravvivono alla chiusura dell'app.
    fn persistent(&self) -> bool;
}

/// Il portachiavi del sistema se risponde, altrimenti la memoria del processo.
pub fn system_store() -> (std::sync::Arc<dyn TokenStore>, Option<String>) {
    match KeyringStore::probe() {
        Ok(store) => (std::sync::Arc::new(store), None),
        Err(reason) => (std::sync::Arc::new(MemoryStore::default()), Some(reason)),
    }
}
