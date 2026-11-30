//! Login a due passi. Fra il primo e il secondo la password resta in questo
//! processo (azzerata alla fine): `verify-otp` la vuole di nuovo e la UI non
//! deve tenerla né rimandarla.

use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use serde::Serialize;
use tokio::sync::Mutex;
use zeroize::Zeroizing;

use crate::api::types::{LoginReply, VpnUser};
use crate::api::ApiClient;
use crate::error::{codes, AppError, AppResult};
use crate::secrets::Tokens;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum LoginOutcome {
    Done { user: VpnUser },
    Otp,
}

struct Pending {
    username: String,
    password: Zeroizing<String>,
}

pub struct Auth {
    pub api: Arc<ApiClient>,
    pending: Mutex<Option<Pending>>,
    user: Mutex<Option<VpnUser>>,
    pub(super) oauth_generation: AtomicU64,
}

impl Auth {
    pub fn new(api: Arc<ApiClient>) -> Self {
        Self { api, pending: Mutex::new(None), user: Mutex::new(None), oauth_generation: AtomicU64::new(0) }
    }

    pub async fn user(&self) -> Option<VpnUser> {
        self.user.lock().await.clone()
    }

    pub async fn login(&self, username: &str, password: &str) -> AppResult<LoginOutcome> {
        let username = username.trim();
        if username.is_empty() || password.is_empty() {
            return Err(AppError::new(codes::INVALID_INPUT));
        }
        *self.pending.lock().await = Some(Pending { username: username.to_owned(), password: Zeroizing::new(password.to_owned()) });
        self.retry_login().await
    }

    /// Ripete il primo passo con le credenziali in attesa (dopo aver configurato la 2FA).
    pub async fn retry_login(&self) -> AppResult<LoginOutcome> {
        let (user, pass) = self.pending_credentials().await?;
        let reply = self.api.login(&user, &pass).await.map_err(|e| unauthorized_as(e, codes::INVALID_CREDENTIALS))?;
        self.finish(reply).await
    }

    pub async fn verify_otp(&self, code: &str) -> AppResult<LoginOutcome> {
        let code = code.trim();
        if code.is_empty() {
            return Err(AppError::new(codes::INVALID_INPUT));
        }
        let (user, pass) = self.pending_credentials().await?;
        let reply = self.api.verify_otp(&user, &pass, code).await.map_err(|e| unauthorized_as(e, codes::OTP_INVALID))?;
        self.finish(reply).await
    }

    pub async fn cancel_pending(&self) {
        *self.pending.lock().await = None;
    }

    async fn pending_credentials(&self) -> AppResult<(String, Zeroizing<String>)> {
        let guard = self.pending.lock().await;
        let p = guard.as_ref().ok_or_else(|| AppError::new(codes::NOT_AUTHENTICATED))?;
        Ok((p.username.clone(), p.password.clone()))
    }

    async fn finish(&self, reply: LoginReply) -> AppResult<LoginOutcome> {
        match (reply.access, reply.refresh) {
            (Some(access), Some(refresh)) => {
                self.cancel_pending().await;
                self.accept_tokens(Tokens { access, refresh }).await
            }
            _ if reply.otp_required => Ok(LoginOutcome::Otp),
            _ => Err(AppError::new(codes::INVALID_RESPONSE)),
        }
    }

    /// Token nuovi (password o OAuth): salvati, poi il profilo.
    pub(super) async fn accept_tokens(&self, tokens: Tokens) -> AppResult<LoginOutcome> {
        let origin = self.api.origin();
        if let Err(e) = self.api.session.set(&origin, tokens).await {
            eprintln!("[auth] portachiavi non scrivibile, sessione solo in memoria: {e}");
        }
        let user = self.api.me().await?;
        *self.user.lock().await = Some(user.clone());
        Ok(LoginOutcome::Done { user })
    }

    /// All'avvio: token nel portachiavi ancora validi → utente; altrimenti `None`.
    pub async fn restore(&self) -> AppResult<Option<VpnUser>> {
        let origin = self.api.origin();
        if !self.api.session.has_tokens().await && !self.api.session.load(&origin).await.unwrap_or(false) {
            return Ok(None);
        }
        let user = self.api.me().await?;
        *self.user.lock().await = Some(user.clone());
        Ok(Some(user))
    }

    /// Uscita: il server mette in blacklist il refresh e revoca il canale; poi via i token.
    pub async fn logout(&self) -> AppResult<()> {
        self.cancel_oauth();
        self.cancel_pending().await;
        let origin = self.api.origin();
        if let (Some(access), Some(refresh)) = (self.api.session.access().await, self.api.session.refresh_token().await)
            && let Err(e) = self.api.logout_server(&access, &refresh).await {
                eprintln!("[auth] logout sul server non riuscito: {e}");
            }
        *self.user.lock().await = None;
        self.api.session.clear(&origin).await
    }

    /// Sessione chiusa dal server (refresh rifiutato): dimentica l'utente.
    pub async fn forget_user(&self) {
        *self.user.lock().await = None;
    }
}

/// Un 401 senza codice al login vuol dire credenziali (o codice) sbagliati.
fn unauthorized_as(e: AppError, code: &str) -> AppError {
    if e.status == Some(401) && e.is(codes::NOT_AUTHENTICATED) {
        return AppError { code: code.to_owned(), ..e };
    }
    e
}
