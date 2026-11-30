//! L'errore che arriva all'interfaccia: un `code` stabile (la UI lo traduce),
//! il testo del server come riserva e i dati che servono a certe schermate
//! (`vai_a` per l'azienda in attesa, `retry_after` per i troppi tentativi).

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, thiserror::Error)]
#[error("{code}: {}", detail.as_deref().unwrap_or(""))]
pub struct AppError {
    pub code: String,
    /// Testo del server o del servizio, già nella lingua di chi risponde.
    pub detail: Option<String>,
    pub status: Option<u16>,
    /// Percorso relativo al server (es. `/it/account/in-attesa/`).
    pub vai_a: Option<String>,
    /// Secondi da attendere prima di riprovare.
    pub retry_after: Option<u64>,
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into(), detail: None, status: None, vai_a: None, retry_after: None }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn with_status(mut self, status: u16) -> Self {
        self.status = Some(status);
        self
    }

    pub fn is(&self, code: &str) -> bool {
        self.code == code
    }

    /// Il server non conosce l'endpoint (backend non ancora aggiornato): 405, o 404
    /// della pagina di Django senza corpo JSON. Un 404 di DRF (`detail`) è «non trovato».
    pub fn is_not_found(&self) -> bool {
        match self.status {
            Some(405) => true,
            Some(404) => self.detail.is_none() && self.code == "http_error",
            _ => false,
        }
    }
}

/// Codici prodotti dall'app stessa (quelli del server e del servizio passano così come sono).
pub mod codes {
    pub const NETWORK: &str = "network";
    pub const TIMEOUT: &str = "timeout";
    pub const INVALID_RESPONSE: &str = "invalid_response";
    pub const SERVER_ERROR: &str = "server_error";
    pub const INVALID_SERVER_URL: &str = "invalid_server_url";
    pub const NOT_AUTHENTICATED: &str = "not_authenticated";
    pub const SESSION_EXPIRED: &str = "session_expired";
    pub const INVALID_CREDENTIALS: &str = "invalid_credentials";
    pub const OTP_INVALID: &str = "otp_invalid";
    pub const TOO_MANY_ATTEMPTS: &str = "too_many_attempts";
    pub const OAUTH_TIMEOUT: &str = "oauth_timeout";
    pub const OAUTH_CANCELLED: &str = "oauth_cancelled";
    pub const KEYRING_UNAVAILABLE: &str = "keyring_unavailable";
    pub const SERVICE_UNAVAILABLE: &str = "service_unavailable";
    pub const FEATURE_UNAVAILABLE: &str = "feature_unavailable";
    pub const DEVICE_NOT_READY: &str = "device_not_ready";
    pub const OTHER_DEVICE: &str = "other_device";
    pub const INVALID_INPUT: &str = "invalid_input";
    pub const DEVICE_ALREADY_READY: &str = "device_already_ready";
    pub const IMPORT_KEY_UNKNOWN: &str = "import_key_unknown";
    pub const UPDATE_FAILED: &str = "update_failed";
    pub const INTERNAL: &str = "internal";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializza_campi_per_la_ui() {
        let e = AppError::new("too_many_attempts").with_detail("Riprova").with_status(429);
        let v = serde_json::to_value(&e).unwrap();
        assert_eq!(v["code"], "too_many_attempts");
        assert_eq!(v["detail"], "Riprova");
        assert_eq!(v["status"], 429);
        assert!(v["vai_a"].is_null());
    }

    #[test]
    fn riconosce_endpoint_mancante() {
        assert!(AppError::new("http_error").with_status(404).is_not_found());
        assert!(AppError::new("x").with_status(405).is_not_found());
        assert!(!AppError::new("http_error").with_status(404).with_detail("Chiave non trovata.").is_not_found());
        assert!(!AppError::new("x").with_status(403).is_not_found());
    }
}
