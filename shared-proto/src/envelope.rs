//! Buste del protocollo: richiesta, risposta, errore.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// `{"id": 7, "method": "tunnel.up", "params": {...}}`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    pub method: String,
    /// Assente o `null` equivale a `{}`.
    #[serde(default)]
    pub params: Value,
}

/// `{"id": 7, "ok": true, "result": {...}}` oppure `{"id": 7, "ok": false, "error": {...}}`.
///
/// `id` è `null` solo se la richiesta era illeggibile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub id: Option<u64>,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorBody>,
}

impl Response {
    pub fn success(id: u64, result: Value) -> Self {
        Self { id: Some(id), ok: true, result: Some(result), error: None }
    }

    pub fn failure(id: Option<u64>, error: ErrorBody) -> Self {
        Self { id, ok: false, result: None, error: Some(error) }
    }
}

/// `{"code": "key_mismatch", "message": "..."}`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[error("{code}: {message}")]
pub struct ErrorBody {
    pub code: ErrorCode,
    pub message: String,
}

impl ErrorBody {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
}

/// Codici d'errore del contratto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    ProtocolMismatch,
    NotAuthorized,
    NoIdentity,
    ConfRejected,
    ConfHasPrivateKey,
    AlreadyUp,
    TunnelFailed,
    Internal,
    /// Riga illeggibile, metodo sconosciuto o parametri non validi.
    BadRequest,
    /// Codice introdotto da un servizio più nuovo di questo crate.
    #[serde(other)]
    Unknown,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ProtocolMismatch => "protocol_mismatch",
            Self::NotAuthorized => "not_authorized",
            Self::NoIdentity => "no_identity",
            Self::ConfRejected => "conf_rejected",
            Self::ConfHasPrivateKey => "conf_has_private_key",
            Self::AlreadyUp => "already_up",
            Self::TunnelFailed => "tunnel_failed",
            Self::Internal => "internal",
            Self::BadRequest => "bad_request",
            Self::Unknown => "unknown",
        }
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
