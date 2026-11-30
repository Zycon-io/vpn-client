//! I token della sessione corrente: in memoria per le richieste, nel
//! portachiavi per il prossimo avvio. Le operazioni sul portachiavi girano su
//! un thread a parte (D-Bus/Keychain sono bloccanti).

use std::sync::{Arc, Mutex as StdMutex};

use tokio::sync::{Mutex, MutexGuard};

use crate::error::{codes, AppError, AppResult};
use crate::secrets::{TokenStore, Tokens};

pub type ExpiredListener = Arc<dyn Fn(&AppError) + Send + Sync>;

pub struct Session {
    store: Arc<dyn TokenStore>,
    tokens: Mutex<Option<Tokens>>,
    on_expired: StdMutex<Option<ExpiredListener>>,
}

impl Session {
    pub fn new(store: Arc<dyn TokenStore>) -> Self {
        Self { store, tokens: Mutex::new(None), on_expired: StdMutex::new(None) }
    }

    pub fn persistent(&self) -> bool {
        self.store.persistent()
    }

    pub fn set_listener(&self, listener: ExpiredListener) {
        *self.on_expired.lock().unwrap() = Some(listener);
    }

    pub(super) async fn lock(&self) -> MutexGuard<'_, Option<Tokens>> {
        self.tokens.lock().await
    }

    pub async fn access(&self) -> Option<String> {
        self.tokens.lock().await.as_ref().map(|t| t.access.clone())
    }

    pub async fn refresh_token(&self) -> Option<String> {
        self.tokens.lock().await.as_ref().map(|t| t.refresh.clone())
    }

    pub async fn has_tokens(&self) -> bool {
        self.tokens.lock().await.is_some()
    }

    /// Carica dal portachiavi i token di `origin` (avvio, cambio server).
    pub async fn load(&self, origin: &str) -> AppResult<bool> {
        let loaded = self.blocking(origin, |s, o| s.load(o)).await?;
        let found = loaded.is_some();
        *self.tokens.lock().await = loaded;
        Ok(found)
    }

    pub async fn set(&self, origin: &str, tokens: Tokens) -> AppResult<()> {
        let mut guard = self.tokens.lock().await;
        self.store_in(&mut guard, origin, tokens).await
    }

    /// Salva con il lucchetto già preso (refresh in corso).
    pub(super) async fn store_in(
        &self,
        guard: &mut MutexGuard<'_, Option<Tokens>>,
        origin: &str,
        tokens: Tokens,
    ) -> AppResult<()> {
        let copy = tokens.clone();
        **guard = Some(tokens);
        self.blocking(origin, move |s, o| s.save(o, &copy)).await
    }

    pub async fn clear(&self, origin: &str) -> AppResult<()> {
        *self.tokens.lock().await = None;
        self.blocking(origin, |s, o| s.clear(o)).await
    }

    /// Sessione finita contro la volontà dell'utente: token via e avviso.
    pub(super) async fn expire_in(
        &self,
        guard: &mut MutexGuard<'_, Option<Tokens>>,
        origin: &str,
        reason: &AppError,
    ) {
        **guard = None;
        let _ = self.blocking(origin, |s, o| s.clear(o)).await;
        let listener = self.on_expired.lock().unwrap().clone();
        if let Some(cb) = listener {
            cb(reason);
        }
    }

    async fn blocking<T, F>(&self, origin: &str, f: F) -> AppResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&dyn TokenStore, &str) -> AppResult<T> + Send + 'static,
    {
        let store = self.store.clone();
        let origin = origin.to_owned();
        tokio::task::spawn_blocking(move || f(store.as_ref(), &origin))
            .await
            .map_err(|e| AppError::new(codes::INTERNAL).with_detail(e.to_string()))?
    }
}
