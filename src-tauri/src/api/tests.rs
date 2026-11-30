//! Client contro un server finto: Bearer, refresh con rotazione, sessione scaduta.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use serde_json::json;
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::ApiClient;
use crate::secrets::{MemoryStore, TokenStore, Tokens};

async fn client_with(server: &MockServer, access: &str, refresh: &str) -> (ApiClient, Arc<MemoryStore>) {
    let store = Arc::new(MemoryStore::default());
    let api = ApiClient::new(&server.uri(), store.clone());
    let tokens = Tokens { access: access.into(), refresh: refresh.into() };
    api.session.set(&server.uri(), tokens).await.unwrap();
    (api, store)
}

fn me() -> serde_json::Value {
    json!({"id": 1, "username": "utente-prova", "full_name": "Admin", "company_name": "Zycon"})
}

#[tokio::test]
async fn refresh_ruota_i_token_e_riprova() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/api/vpn/me/")).and(header("authorization", "Bearer vecchio"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"code": "token_not_valid"})))
        .mount(&server).await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/refresh/")).and(body_json(json!({"refresh": "r1"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"access": "nuovo", "refresh": "r2"})))
        .expect(1).mount(&server).await;
    Mock::given(method("GET")).and(path("/api/vpn/me/")).and(header("authorization", "Bearer nuovo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(me()))
        .mount(&server).await;

    let (api, store) = client_with(&server, "vecchio", "r1").await;
    assert_eq!(api.me().await.unwrap().username, "utente-prova");
    let saved = store.load(&server.uri()).unwrap().unwrap();
    assert_eq!((saved.access.as_str(), saved.refresh.as_str()), ("nuovo", "r2"));
}

#[tokio::test]
async fn refresh_concorrenti_ne_fanno_uno_solo() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/api/vpn/me/")).and(header("authorization", "Bearer vecchio"))
        .respond_with(ResponseTemplate::new(401)).mount(&server).await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/refresh/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"access": "nuovo", "refresh": "r2"})))
        .expect(1).mount(&server).await;
    Mock::given(method("GET")).and(path("/api/vpn/me/")).and(header("authorization", "Bearer nuovo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(me())).mount(&server).await;

    let (api, _) = client_with(&server, "vecchio", "r1").await;
    let (a, b, c) = tokio::join!(api.me(), api.me(), api.me());
    assert!(a.is_ok() && b.is_ok() && c.is_ok());
}

#[tokio::test]
async fn refresh_revocato_chiude_la_sessione_col_motivo() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/api/vpn/projects/"))
        .respond_with(ResponseTemplate::new(401)).mount(&server).await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/refresh/"))
        .respond_with(ResponseTemplate::new(401).set_body_json(
            json!({"detail": "Token revocato: accedi di nuovo.", "code": "token_not_valid"})))
        .mount(&server).await;

    let (api, store) = client_with(&server, "a", "r").await;
    let seen = Arc::new(AtomicUsize::new(0));
    let counter = seen.clone();
    api.session.set_listener(Arc::new(move |e| {
        assert_eq!(e.code, "session_expired");
        counter.fetch_add(1, Ordering::SeqCst);
    }));
    let err = api.projects().await.unwrap_err();
    assert_eq!(err.code, "session_expired");
    assert_eq!(err.detail.as_deref(), Some("Token revocato: accedi di nuovo."));
    assert_eq!(seen.load(Ordering::SeqCst), 1);
    assert!(store.load(&server.uri()).unwrap().is_none());
    assert!(!api.session.has_tokens().await);
}

#[tokio::test]
async fn rete_assente_non_cancella_i_token() {
    let store = Arc::new(MemoryStore::default());
    let api = ApiClient::new("http://127.0.0.1:9", store.clone());
    api.session.set("http://127.0.0.1:9", Tokens { access: "a".into(), refresh: "r".into() }).await.unwrap();
    assert_eq!(api.me().await.unwrap_err().code, "network");
    assert!(api.session.has_tokens().await);
}

#[tokio::test]
async fn provider_assenti_e_connessioni_con_chiave() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/api/vpn/auth/providers/"))
        .respond_with(ResponseTemplate::new(404)).mount(&server).await;
    Mock::given(method("GET")).and(path("/api/vpn/projects/3/connections/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"id": 1, "uuid": "u1", "identifier": "a", "registration_number": null,
             "vpn_client_ip_address": "10.0.0.2", "connection_type": "client",
             "connection_enabled": true, "has_config": true, "is_host": false, "is_guest": false,
             "client_public_key": "PK", "user_key_id": 4},
            {"id": 2, "uuid": "u2", "identifier": "b", "registration_number": null,
             "vpn_client_ip_address": null, "connection_type": "device"}
        ]))).mount(&server).await;
    let (api, _) = client_with(&server, "a", "r").await;
    assert_eq!(api.providers().await.unwrap(), None);
    let list = api.connections(3).await.unwrap();
    assert_eq!(list[0].client_public_key, Some(Some("PK".into())));
    assert_eq!(list[0].user_key_id, Some(4));
    assert_eq!(list[1].client_public_key, None);
}

#[tokio::test]
async fn stato_delle_connessioni_dal_cloud() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/api/vpn/projects/1/connections/status/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "server_up": true, "threshold_seconds": 180,
            "connections": [{"id": 20, "uuid": "u", "identifier": "Taki", "on_server": true,
                "is_connected": true, "latest_handshake": "2026-11-27T10:00:00Z",
                "latest_handshake_seconds": 12, "transfer_rx_bytes": 2048, "transfer_tx_bytes": 1024,
                "transfer_rx": "2.0 KiB", "transfer_tx": "1.0 KiB", "endpoint": "1.2.3.4:5"}]})))
        .mount(&server).await;
    Mock::given(method("GET")).and(path("/api/vpn/projects/2/connections/status/"))
        .respond_with(ResponseTemplate::new(404).set_body_string("<h1>Not Found</h1>")).mount(&server).await;
    let (api, _) = client_with(&server, "a", "r").await;
    let list = api.connections_status(1).await.unwrap().unwrap();
    assert_eq!((list[0].id, list[0].is_connected, list[0].rx_bytes), (20, true, Some(2048)));
    assert_eq!(api.connections_status(2).await.unwrap(), None);
}
