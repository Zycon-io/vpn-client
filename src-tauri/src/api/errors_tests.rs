use reqwest::header::{HeaderMap, HeaderValue, RETRY_AFTER};
use serde_json::json;

use super::from_response;

fn no_headers() -> HeaderMap {
    HeaderMap::new()
}

#[test]
fn otp_non_configurato_usa_error_code() {
    let body = json!({"detail": "Configura il 2FA", "error_code": "otp_not_configured"});
    let e = from_response(403, &no_headers(), &body);
    assert_eq!(e.code, "otp_not_configured");
    assert_eq!(e.detail.as_deref(), Some("Configura il 2FA"));
}

#[test]
fn account_in_attesa_porta_vai_a() {
    let body = json!({"detail": "In attesa", "code": "account_in_attesa",
                      "stato": "in_attesa", "vai_a": "/it/account/in-attesa/"});
    let e = from_response(403, &no_headers(), &body);
    assert_eq!(e.code, "account_in_attesa");
    assert_eq!(e.vai_a.as_deref(), Some("/it/account/in-attesa/"));
}

#[test]
fn vai_a_assoluto_scartato() {
    let body = json!({"code": "account_in_attesa", "vai_a": "https://altrove.example/"});
    assert_eq!(from_response(403, &no_headers(), &body).vai_a, None);
}

#[test]
fn troppi_tentativi_legge_i_minuti_dal_testo() {
    let body = json!({"detail": "Troppi tentativi di accesso. Riprova tra 5 minuti.",
                      "error_code": "too_many_attempts"});
    let e = from_response(429, &no_headers(), &body);
    assert_eq!(e.code, "too_many_attempts");
    assert_eq!(e.retry_after, Some(300));
}

#[test]
fn troppi_tentativi_preferisce_retry_after() {
    let mut h = HeaderMap::new();
    h.insert(RETRY_AFTER, HeaderValue::from_static("42"));
    let e = from_response(429, &h, &json!({"detail": "Riprova tra 5 minuti"}));
    assert_eq!(e.retry_after, Some(42));
}

#[test]
fn otp_bloccato_senza_codice_diventa_too_many_attempts() {
    let e = from_response(429, &no_headers(), &json!({"detail": "Troppi tentativi OTP."}));
    assert_eq!(e.code, "too_many_attempts");
    assert_eq!(e.retry_after, Some(60));
}

#[test]
fn detail_lista_drf_e_codici_predefiniti() {
    let e = from_response(400, &no_headers(), &json!({"detail": ["Campo obbligatorio"]}));
    assert_eq!(e.detail.as_deref(), Some("Campo obbligatorio"));
    assert_eq!(e.code, "http_error");
    assert_eq!(from_response(502, &no_headers(), &json!({})).code, "server_error");
    assert_eq!(from_response(401, &no_headers(), &json!({})).code, "not_authenticated");
}

#[test]
fn codici_di_licenza_e_limite() {
    for code in ["plan_limit_reached", "vpn_license_required", "connection_forbidden",
                 "access_mode_restricted", "pkce_invalid", "token_not_valid"] {
        let e = from_response(403, &no_headers(), &json!({"detail": "x", "code": code}));
        assert_eq!(e.code, code);
    }
}
