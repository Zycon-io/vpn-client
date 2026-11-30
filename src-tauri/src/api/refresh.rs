//! Rinnovo dei token con rotazione (`POST /api/vpn/auth/refresh/`).
//!
//! Un rinnovo alla volta: chi arriva mentre un altro sta rinnovando trova il
//! token nuovo e non ne chiede un secondo (col refresh ruotato in blacklist il
//! secondo fallirebbe e chiuderebbe la sessione per niente). Se il server
//! rifiuta il refresh (revocato dal cambio password, reset 2FA, logout da
//! altrove, azienda in attesa) la sessione finisce con il motivo del server.

use reqwest::Method;
use serde::Deserialize;
use serde_json::json;

use super::client::ApiClient;
use crate::error::{codes, AppError, AppResult};
use crate::secrets::Tokens;

#[derive(Deserialize)]
struct RefreshReply {
    access: String,
    #[serde(default)]
    refresh: Option<String>,
}

impl ApiClient {
    /// Restituisce un access valido diverso da `used`, rinnovando se serve.
    pub(super) async fn refresh_after(&self, used: &str) -> AppResult<String> {
        let origin = self.origin();
        let mut guard = self.session.lock().await;
        let current = match guard.as_ref() {
            None => return Err(AppError::new(codes::SESSION_EXPIRED)),
            Some(t) if t.access != used => return Ok(t.access.clone()),
            Some(t) => t.refresh.clone(),
        };
        let body = json!({ "refresh": current });
        match self.send(Method::POST, "/api/vpn/auth/refresh/", Some(&body), None).await {
            Ok(reply) => {
                let r: RefreshReply = reply.decode()?;
                let tokens = Tokens { access: r.access.clone(), refresh: r.refresh.unwrap_or(current) };
                // Il portachiavi può fallire: la sessione in memoria resta valida.
                let _ = self.session.store_in(&mut guard, &origin, tokens).await;
                Ok(r.access)
            }
            Err(e) if matches!(e.status, Some(400 | 401 | 403)) => {
                let reason = expired_reason(e);
                self.session.expire_in(&mut guard, &origin, &reason).await;
                Err(reason)
            }
            Err(e) => Err(e),
        }
    }
}

/// L'azienda in attesa resta tale (ha la sua schermata); il resto è «sessione scaduta».
fn expired_reason(e: AppError) -> AppError {
    if e.is("account_in_attesa") {
        return e;
    }
    AppError { code: codes::SESSION_EXPIRED.to_owned(), ..e }
}
