//! Gli endpoint di `/api/vpn/` (stessi di `src/main/services/api-client.ts`,
//! più logout, provider, revoca chiave e stato delle connessioni).

use reqwest::Method;
use serde_json::{json, Value};

use super::client::ApiClient;
use super::types::*;
use crate::error::AppResult;

impl ApiClient {
    pub async fn login(&self, username: &str, password: &str) -> AppResult<LoginReply> {
        let body = json!({ "username": username, "password": password });
        self.public(Method::POST, "/api/vpn/auth/login/", Some(&body)).await?.decode()
    }

    pub async fn verify_otp(&self, username: &str, password: &str, code: &str) -> AppResult<LoginReply> {
        let body = json!({ "username": username, "password": password, "otp_code": code });
        self.public(Method::POST, "/api/vpn/auth/verify-otp/", Some(&body)).await?.decode()
    }

    /// `None` finché l'utente non ha confermato nel browser (202).
    pub async fn oauth_poll(&self, session_id: &str, verifier: &str) -> AppResult<Option<LoginReply>> {
        let body = json!({ "session_id": session_id, "code_verifier": verifier });
        let reply = self.public(Method::POST, "/api/vpn/auth/oauth-poll/", Some(&body)).await?;
        if reply.status == 202 {
            return Ok(None);
        }
        reply.decode().map(Some)
    }

    /// `None` se il server non espone ancora l'endpoint.
    pub async fn providers(&self) -> AppResult<Option<Providers>> {
        match self.public(Method::GET, "/api/vpn/auth/providers/", None).await {
            Ok(reply) => reply.decode().map(Some),
            Err(e) if e.is_not_found() => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub async fn logout_server(&self, access: &str, refresh: &str) -> AppResult<()> {
        let body = json!({ "refresh": refresh });
        self.send(Method::POST, "/api/vpn/auth/logout/", Some(&body), Some(access)).await.map(|_| ())
    }

    pub async fn me(&self) -> AppResult<VpnUser> {
        self.authed(Method::GET, "/api/vpn/me/", None).await?.decode()
    }

    pub async fn projects(&self) -> AppResult<Vec<VpnProject>> {
        self.authed(Method::GET, "/api/vpn/projects/", None).await?.decode()
    }

    pub async fn connections(&self, project: u64) -> AppResult<Vec<VpnConnection>> {
        let path = format!("/api/vpn/projects/{project}/connections/");
        self.authed(Method::GET, &path, None).await?.decode()
    }

    pub async fn create_connection(&self, project: u64, name: &str, key_id: u64) -> AppResult<VpnConnection> {
        let path = format!("/api/vpn/projects/{project}/connections/create/");
        let body = json!({ "identifier": name, "user_key_id": key_id });
        self.authed(Method::POST, &path, Some(&body)).await?.decode()
    }

    pub async fn connection_config(&self, project: u64, connection: u64) -> AppResult<VpnConfig> {
        let path = format!("/api/vpn/projects/{project}/connections/{connection}/config/");
        self.authed(Method::GET, &path, None).await?.decode()
    }

    /// Stato visto dal cloud; `None` se il server non ha ancora l'endpoint.
    pub async fn connections_status(&self, project: u64) -> AppResult<Option<Vec<ServerConnectionStatus>>> {
        let path = format!("/api/vpn/projects/{project}/connections/status/");
        match self.authed(Method::GET, &path, None).await {
            Ok(reply) => super::client::Reply { body: status_list(reply.body), ..reply }.decode().map(Some),
            Err(e) if e.is_not_found() => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub async fn keys(&self) -> AppResult<Vec<VpnUserKey>> {
        self.authed(Method::GET, "/api/vpn/me/keys/", None).await?.decode()
    }

    pub async fn create_key(&self, public_key: &str, description: &str) -> AppResult<VpnUserKey> {
        let body = json!({ "key": public_key, "description": description });
        self.authed(Method::POST, "/api/vpn/me/keys/", Some(&body)).await?.decode()
    }

    /// Revoca di un dispositivo (Fase 1-9). L'errore 404/405 dice che manca.
    pub async fn delete_key(&self, key_id: u64) -> AppResult<()> {
        let path = format!("/api/vpn/me/keys/{key_id}/");
        self.authed(Method::DELETE, &path, None).await.map(|_| ())
    }
}

/// Accetta sia la lista sia `{"connections": [...]}`.
fn status_list(body: Value) -> Value {
    match body {
        Value::Object(mut map) => map.remove("connections").or_else(|| map.remove("results")).unwrap_or(Value::Array(vec![])),
        other => other,
    }
}
