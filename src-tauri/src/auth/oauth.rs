//! Accesso con Google / Microsoft: browser di sistema + polling con PKCE.
//!
//! Il browser apre `/oauth/login/<backend>/` con ritorno su `oauth-exchange`
//! (solo la challenge); l'utente conferma lì; l'app chiede ogni 2 secondi
//! `oauth-poll` col verifier finché arrivano i token (202 = non ancora).
//! L'attesa si annulla dalla UI (`cancel_oauth`) o scade dopo 5 minuti.

use std::sync::atomic::Ordering;
use std::time::Duration;

use tokio::time::{sleep, Instant};

use super::flow::{Auth, LoginOutcome};
use super::pkce::{backend_for, Pkce};
use crate::error::{codes, AppError, AppResult};
use crate::secrets::Tokens;

pub const POLL_INTERVAL: Duration = Duration::from_secs(2);
pub const POLL_TIMEOUT: Duration = Duration::from_secs(300);

impl Auth {
    pub fn cancel_oauth(&self) {
        self.oauth_generation.fetch_add(1, Ordering::SeqCst);
    }

    /// `open` riceve l'URL da aprire nel browser (iniettato per i test).
    pub async fn oauth<F>(&self, provider: &str, open: F) -> AppResult<LoginOutcome>
    where
        F: FnOnce(&str) -> AppResult<()>,
    {
        self.oauth_with(provider, open, POLL_INTERVAL, POLL_TIMEOUT).await
    }

    pub(super) async fn oauth_with<F>(
        &self,
        provider: &str,
        open: F,
        interval: Duration,
        timeout: Duration,
    ) -> AppResult<LoginOutcome>
    where
        F: FnOnce(&str) -> AppResult<()>,
    {
        let backend = backend_for(provider).ok_or_else(|| AppError::new(codes::INVALID_INPUT))?;
        let generation = self.oauth_generation.fetch_add(1, Ordering::SeqCst) + 1;
        let pkce = Pkce::generate();
        open(&pkce.login_url(&self.api.origin(), backend))?;
        let deadline = Instant::now() + timeout;
        loop {
            sleep(interval).await;
            if self.oauth_generation.load(Ordering::SeqCst) != generation {
                return Err(AppError::new(codes::OAUTH_CANCELLED));
            }
            if Instant::now() >= deadline {
                return Err(AppError::new(codes::OAUTH_TIMEOUT));
            }
            match self.api.oauth_poll(&pkce.session_id, &pkce.verifier).await {
                Ok(None) => continue,
                Ok(Some(reply)) => {
                    let (Some(access), Some(refresh)) = (reply.access, reply.refresh) else {
                        return Err(AppError::new(codes::INVALID_RESPONSE));
                    };
                    return self.accept_tokens(Tokens { access, refresh }).await;
                }
                // Rete instabile mentre l'utente è nel browser: si riprova.
                Err(e) if e.is(codes::NETWORK) || e.is(codes::TIMEOUT) => continue,
                Err(e) => return Err(e),
            }
        }
    }
}
