//! Client HTTP di `/api/vpn/`: base del server, invio, decodifica, Bearer con
//! refresh automatico (vedi `refresh.rs`).

use std::sync::{Arc, RwLock};
use std::time::Duration;

use reqwest::Method;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::errors;
use super::session::Session;
use crate::error::{codes, AppError, AppResult};
use crate::secrets::TokenStore;

/// Risposta riuscita (2xx): stato e corpo JSON (`Null` se vuoto).
#[derive(Debug)]
pub struct Reply {
    pub status: u16,
    pub body: Value,
}

impl Reply {
    pub fn decode<T: DeserializeOwned>(self) -> AppResult<T> {
        serde_json::from_value(self.body)
            .map_err(|e| AppError::new(codes::INVALID_RESPONSE).with_detail(e.to_string()))
    }
}

pub struct ApiClient {
    pub(super) http: reqwest::Client,
    origin: RwLock<String>,
    language: RwLock<String>,
    pub session: Session,
}

impl ApiClient {
    pub fn new(origin: &str, store: Arc<dyn TokenStore>) -> Self {
        let http = reqwest::Client::builder()
            .user_agent(concat!("ZyconVPN/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .expect("client HTTP");
        Self {
            http,
            origin: RwLock::new(origin.to_owned()),
            language: RwLock::new("it".to_owned()),
            session: Session::new(store),
        }
    }

    pub fn origin(&self) -> String {
        self.origin.read().unwrap().clone()
    }

    pub fn set_origin(&self, origin: &str) {
        *self.origin.write().unwrap() = origin.to_owned();
    }

    /// Lingua dei messaggi del server (`Accept-Language`).
    pub fn set_language(&self, lang: &str) {
        *self.language.write().unwrap() = lang.to_owned();
    }

    pub fn language(&self) -> String {
        self.language.read().unwrap().clone()
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{}", self.origin(), path)
    }

    /// Una richiesta, senza token o con il token indicato.
    pub(super) async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
        bearer: Option<&str>,
    ) -> AppResult<Reply> {
        let lang = self.language.read().unwrap().clone();
        let mut req = self.http.request(method, self.url(path)).header("Accept-Language", lang);
        if let Some(token) = bearer {
            req = req.bearer_auth(token);
        }
        if let Some(json) = body {
            req = req.json(json);
        }
        let resp = req.send().await.map_err(|e| errors::from_transport(&e))?;
        let status = resp.status().as_u16();
        let headers = resp.headers().clone();
        let bytes = resp.bytes().await.map_err(|e| errors::from_transport(&e))?;
        let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        if (200..300).contains(&status) {
            Ok(Reply { status, body })
        } else {
            Err(errors::from_response(status, &headers, &body))
        }
    }

    /// Richiesta pubblica (login, polling OAuth, provider).
    pub async fn public(&self, method: Method, path: &str, body: Option<&Value>) -> AppResult<Reply> {
        self.send(method, path, body, None).await
    }

    /// Richiesta autenticata: al primo 401 rinnova i token e riprova una volta.
    pub async fn authed(&self, method: Method, path: &str, body: Option<&Value>) -> AppResult<Reply> {
        let used = self
            .session
            .access()
            .await
            .ok_or_else(|| AppError::new(codes::NOT_AUTHENTICATED))?;
        match self.send(method.clone(), path, body, Some(&used)).await {
            Err(e) if e.status == Some(401) => {
                let fresh = self.refresh_after(&used).await?;
                self.send(method, path, body, Some(&fresh)).await
            }
            other => other,
        }
    }
}
