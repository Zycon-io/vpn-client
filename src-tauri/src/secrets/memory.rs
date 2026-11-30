//! Token solo in memoria: per i test e quando il portachiavi non risponde.

use std::collections::HashMap;
use std::sync::Mutex;

use super::{TokenStore, Tokens};
use crate::error::AppResult;

#[derive(Default)]
pub struct MemoryStore {
    entries: Mutex<HashMap<String, Tokens>>,
}

impl TokenStore for MemoryStore {
    fn load(&self, origin: &str) -> AppResult<Option<Tokens>> {
        Ok(self.entries.lock().unwrap().get(origin).cloned())
    }

    fn save(&self, origin: &str, tokens: &Tokens) -> AppResult<()> {
        self.entries.lock().unwrap().insert(origin.to_owned(), tokens.clone());
        Ok(())
    }

    fn clear(&self, origin: &str) -> AppResult<()> {
        self.entries.lock().unwrap().remove(origin);
        Ok(())
    }

    fn persistent(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salva_legge_cancella() {
        let store = MemoryStore::default();
        let t = Tokens { access: "a".into(), refresh: "r".into() };
        store.save("https://x", &t).unwrap();
        assert_eq!(store.load("https://x").unwrap(), Some(t));
        assert_eq!(store.load("https://y").unwrap(), None);
        store.clear("https://x").unwrap();
        assert_eq!(store.load("https://x").unwrap(), None);
    }

    #[test]
    fn debug_non_mostra_i_token() {
        let t = Tokens { access: "segreto".into(), refresh: "segreto".into() };
        assert!(!format!("{t:?}").contains("segreto"));
    }
}
