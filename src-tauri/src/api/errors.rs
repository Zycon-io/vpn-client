//! Dalla risposta d'errore del backend a [`AppError`].
//!
//! Il backend mette il motivo in `code` o `error_code` (a volte entrambi),
//! il testo in `detail`, e per l'azienda in attesa anche `vai_a`. I 429 dicono
//! l'attesa solo a parole («Riprova tra 5 minuti»): si legge `Retry-After` se
//! c'è, poi il numero nel testo, altrimenti un minuto.

use reqwest::header::{HeaderMap, RETRY_AFTER};
use serde_json::Value;

use crate::error::{codes, AppError};

pub fn from_response(status: u16, headers: &HeaderMap, body: &Value) -> AppError {
    let code = string_field(body, "code")
        .or_else(|| string_field(body, "error_code"))
        .unwrap_or_else(|| default_code(status).to_owned());
    let mut err = AppError::new(code).with_status(status);
    err.detail = detail_text(body);
    err.vai_a = string_field(body, "vai_a").filter(|p| p.starts_with('/'));
    if status == 429 || err.is(codes::TOO_MANY_ATTEMPTS) {
        err.code = codes::TOO_MANY_ATTEMPTS.to_owned();
        err.retry_after = Some(retry_after(headers, body, err.detail.as_deref()));
    }
    err
}

fn default_code(status: u16) -> &'static str {
    match status {
        401 => codes::NOT_AUTHENTICATED,
        429 => codes::TOO_MANY_ATTEMPTS,
        500..=599 => codes::SERVER_ERROR,
        _ => "http_error",
    }
}

fn string_field(body: &Value, key: &str) -> Option<String> {
    body.get(key).and_then(Value::as_str).map(str::to_owned).filter(|s| !s.is_empty())
}

/// `detail` può essere un testo, una lista di testi (validazione DRF) o mancare.
fn detail_text(body: &Value) -> Option<String> {
    match body.get("detail") {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        Some(Value::Array(items)) => items.iter().find_map(Value::as_str).map(str::to_owned),
        _ => None,
    }
}

fn retry_after(headers: &HeaderMap, body: &Value, detail: Option<&str>) -> u64 {
    if let Some(secs) = body.get("retry_after").and_then(Value::as_u64) {
        return secs.max(1);
    }
    let header = headers.get(RETRY_AFTER).and_then(|v| v.to_str().ok());
    if let Some(secs) = header.and_then(|v| v.trim().parse::<u64>().ok()) {
        return secs.max(1);
    }
    detail.and_then(first_number).map(|m| m * 60).unwrap_or(60)
}

fn first_number(text: &str) -> Option<u64> {
    let digits: String = text
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok().filter(|n| *n > 0)
}

/// Errori di trasporto (rete, tempo scaduto, corpo illeggibile).
pub fn from_transport(e: &reqwest::Error) -> AppError {
    let code = if e.is_timeout() {
        codes::TIMEOUT
    } else if e.is_decode() {
        codes::INVALID_RESPONSE
    } else {
        codes::NETWORK
    };
    AppError::new(code).with_detail(e.to_string())
}

#[cfg(test)]
#[path = "errors_tests.rs"]
mod tests;
