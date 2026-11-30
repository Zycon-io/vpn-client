//! Flussi di accesso contro un server finto.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;
use wiremock::matchers::{body_json, body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::{Auth, LoginOutcome};
use crate::api::ApiClient;
use crate::secrets::{MemoryStore, TokenStore};

fn auth_for(server: &MockServer) -> (Auth, Arc<MemoryStore>) {
    let store = Arc::new(MemoryStore::default());
    (Auth::new(Arc::new(ApiClient::new(&server.uri(), store.clone()))), store)
}

async fn mount_me(server: &MockServer) {
    Mock::given(method("GET")).and(path("/api/vpn/me/")).and(header("authorization", "Bearer A"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"id": 7, "username": "mario", "full_name": "Mario", "company_name": "ACME"})))
        .mount(server).await;
}

#[tokio::test]
async fn password_poi_codice_totp() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/login/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"otp_required": true})))
        .mount(&server).await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/verify-otp/"))
        .and(body_json(json!({"username": "mario", "password": "pw", "otp_code": "123456"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"access": "A", "refresh": "R"})))
        .mount(&server).await;
    mount_me(&server).await;
    let (auth, store) = auth_for(&server);
    assert!(matches!(auth.login(" mario ", "pw").await.unwrap(), LoginOutcome::Otp));
    let LoginOutcome::Done { user } = auth.verify_otp("123456").await.unwrap() else { panic!() };
    assert_eq!(user.id, 7);
    assert!(store.load(&server.uri()).unwrap().is_some());
    // La password non resta dopo l'accesso.
    assert_eq!(auth.verify_otp("1").await.unwrap_err().code, "not_authenticated");
}

#[tokio::test]
async fn errori_di_login_per_codice() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/login/")).and(body_partial_json(json!({"username": "a"})))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"detail": "Credenziali non valide."})))
        .mount(&server).await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/login/")).and(body_partial_json(json!({"username": "b"})))
        .respond_with(ResponseTemplate::new(403).set_body_json(
            json!({"detail": "Configura il 2FA", "error_code": "otp_not_configured"})))
        .mount(&server).await;
    let (auth, _) = auth_for(&server);
    assert_eq!(auth.login("a", "x").await.unwrap_err().code, "invalid_credentials");
    assert_eq!(auth.login("b", "x").await.unwrap_err().code, "otp_not_configured");
    // «Riprova» dopo la configurazione nel browser usa le stesse credenziali.
    assert_eq!(auth.retry_login().await.unwrap_err().code, "otp_not_configured");
    assert_eq!(auth.login("", "x").await.unwrap_err().code, "invalid_input");
}

#[tokio::test]
async fn codice_sbagliato_e_logout_sul_server() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/login/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"access": "A", "refresh": "R", "otp_required": false})))
        .mount(&server).await;
    mount_me(&server).await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/logout/")).and(header("authorization", "Bearer A"))
        .and(body_json(json!({"refresh": "R"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"detail": "Sessione chiusa."})))
        .expect(1).mount(&server).await;
    let (auth, store) = auth_for(&server);
    assert!(matches!(auth.login("mario", "pw").await.unwrap(), LoginOutcome::Done { .. }));
    auth.logout().await.unwrap();
    assert!(store.load(&server.uri()).unwrap().is_none());
    assert!(auth.user().await.is_none());
}

#[tokio::test]
async fn oauth_attende_poi_riceve_i_token() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/oauth-poll/"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({"status": "pending"})))
        .up_to_n_times(2).mount(&server).await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/oauth-poll/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"access": "A", "refresh": "R"})))
        .mount(&server).await;
    mount_me(&server).await;
    let (auth, _) = auth_for(&server);
    let opened = Arc::new(Mutex::new(String::new()));
    let sink = opened.clone();
    let open = move |url: &str| { *sink.lock().unwrap() = url.to_owned(); Ok(()) };
    let out = auth.oauth_with("google", open, Duration::from_millis(5), Duration::from_secs(5)).await.unwrap();
    assert!(matches!(out, LoginOutcome::Done { .. }));
    assert!(opened.lock().unwrap().contains("/oauth/login/google-oauth2/"));
}

#[tokio::test]
async fn oauth_verifier_rifiutato_e_annullamento() {
    let server = MockServer::start().await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/oauth-poll/"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"detail": "x", "error_code": "pkce_invalid"})))
        .mount(&server).await;
    let (auth, _) = auth_for(&server);
    let e = auth.oauth_with("microsoft", |_| Ok(()), Duration::from_millis(5), Duration::from_secs(5)).await;
    assert_eq!(e.unwrap_err().code, "pkce_invalid");

    let auth = Arc::new(auth);
    let waiting = auth.clone();
    let task = tokio::spawn(async move {
        waiting.oauth_with("google", |_| Ok(()), Duration::from_millis(50), Duration::from_secs(5)).await
    });
    tokio::time::sleep(Duration::from_millis(10)).await;
    auth.cancel_oauth();
    assert_eq!(task.await.unwrap().unwrap_err().code, "oauth_cancelled");
}
