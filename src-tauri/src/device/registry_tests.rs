//! Scenari di chiavi e dispositivi contro un server e un servizio finti.

use std::sync::Arc;

use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};
use zeroize::Zeroizing;

use super::*;
use crate::secrets::{MemoryStore, Tokens};
use crate::settings::Settings;
use crate::vpnd::fake::FakeService;

const ACCOUNT: &str = "h#7";
const PRIV: &str = "yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=";
const PUB: &str = "HIgo9xNzJMWLKASShiTqIybxZ0U3wGLiUeJ1PKf8ykw=";

async fn manager(server: &MockServer, svc: FakeService) -> (DeviceManager, Arc<FakeService>) {
    let api = Arc::new(ApiClient::new(&server.uri(), Arc::new(MemoryStore::default())));
    api.session.set(&server.uri(), Tokens { access: "A".into(), refresh: "R".into() }).await.unwrap();
    let svc = Arc::new(svc);
    let settings = Arc::new(SettingsStore::in_memory(Settings::default()));
    (DeviceManager { api, vpnd: svc.clone(), settings }, svc)
}

fn key(id: u64, k: &str, name: &str) -> serde_json::Value {
    json!({"id": id, "key": k, "description": name, "created_at": "2026-11-27T10:00:00Z"})
}

async fn keys(server: &MockServer, list: serde_json::Value) {
    Mock::given(method("GET")).and(path("/api/vpn/me/keys/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(list)).mount(server).await;
}

#[tokio::test]
async fn primo_avvio_genera_e_registra_col_nome_del_pc() {
    let server = MockServer::start().await;
    keys(&server, json!([key(1, "ALTRO", "Portatile")])).await;
    Mock::given(method("POST")).and(path("/api/vpn/me/keys/"))
        .and(body_json(json!({"key": "GEN1", "description": "PC Ufficio"})))
        .respond_with(ResponseTemplate::new(201).set_body_json(key(9, "GEN1", "PC Ufficio")))
        .expect(1).mount(&server).await;
    let (m, _) = manager(&server, FakeService::default()).await;
    assert!(matches!(m.status(ACCOUNT).await.unwrap(), DeviceStatus::NeedsSetup { .. }));
    let device = m.setup(ACCOUNT, " PC Ufficio ").await.unwrap();
    assert_eq!((device.user_key_id, device.public_key.as_str()), (9, "GEN1"));
    assert_eq!(m.settings.get().devices[ACCOUNT], device);
    assert!(m.setup(ACCOUNT, "  ").await.is_err());
}

#[tokio::test]
async fn chiave_gia_registrata_e_lista_dispositivi() {
    let server = MockServer::start().await;
    keys(&server, json!([key(1, "ALTRO", "Portatile"), key(2, PUB, "Questo PC")])).await;
    let (m, _) = manager(&server, FakeService::with_identity(ACCOUNT, PUB)).await;
    let DeviceStatus::Ready { device } = m.status(ACCOUNT).await.unwrap() else { panic!() };
    assert_eq!(device.user_key_id, 2);
    let list = m.list(ACCOUNT).await.unwrap();
    assert_eq!(list.iter().filter(|d| d.this_device).map(|d| d.id).collect::<Vec<_>>(), vec![2]);
}

#[tokio::test]
async fn revocata_altrove_poi_nuova_chiave() {
    let server = MockServer::start().await;
    keys(&server, json!([])).await;
    Mock::given(method("POST")).and(path("/api/vpn/me/keys/"))
        .respond_with(ResponseTemplate::new(201).set_body_json(key(5, "GEN1", "PC")))
        .mount(&server).await;
    let (m, svc) = manager(&server, FakeService::with_identity(ACCOUNT, PUB)).await;
    m.settings.update(|s| { s.devices.insert(ACCOUNT.into(), DeviceRecord {
        name: "PC".into(), public_key: PUB.into(), user_key_id: 2 }); }).unwrap();
    assert!(matches!(m.status(ACCOUNT).await.unwrap(), DeviceStatus::Revoked { .. }));
    let device = m.setup(ACCOUNT, "PC").await.unwrap();
    assert_eq!(device.public_key, "GEN1");
    assert_eq!(svc.identities.lock().unwrap()[ACCOUNT], "GEN1");
}

#[tokio::test]
async fn revoca_di_questo_pc_e_server_senza_endpoint() {
    let server = MockServer::start().await;
    keys(&server, json!([key(2, PUB, "Questo PC"), key(3, "ALTRO", "Vecchio")])).await;
    Mock::given(method("DELETE")).and(path("/api/vpn/me/keys/2/"))
        .respond_with(ResponseTemplate::new(204)).expect(1).mount(&server).await;
    Mock::given(method("DELETE")).and(path("/api/vpn/me/keys/3/"))
        .respond_with(ResponseTemplate::new(405)).mount(&server).await;
    Mock::given(method("DELETE")).and(path("/api/vpn/me/keys/4/"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"detail": "Chiave non trovata."})))
        .mount(&server).await;
    let (m, svc) = manager(&server, FakeService::with_identity(ACCOUNT, PUB)).await;
    assert_eq!(m.revoke(ACCOUNT, 3).await.unwrap_err().code, "feature_unavailable");
    assert_eq!(m.revoke(ACCOUNT, 4).await.unwrap_err().status, Some(404));
    assert!(svc.identities.lock().unwrap().contains_key(ACCOUNT));
    m.revoke(ACCOUNT, 2).await.unwrap();
    assert!(!svc.identities.lock().unwrap().contains_key(ACCOUNT));
}

#[tokio::test]
async fn importazione_solo_di_chiavi_registrate() {
    let server = MockServer::start().await;
    keys(&server, json!([key(4, PUB, "Reinstallato")])).await;
    let svc = FakeService::default();
    svc.imports.lock().unwrap().insert(PRIV.into(), PUB.into());
    let (m, svc) = manager(&server, svc).await;
    let device = m.import(ACCOUNT, Zeroizing::new(PRIV.into())).await.unwrap();
    assert_eq!((device.user_key_id, device.name.as_str()), (4, "Reinstallato"));
    assert_eq!(svc.identities.lock().unwrap()[ACCOUNT], PUB);

    let svc = FakeService::default();
    let other = "oFN1Ue2RqKBKxHnlRZoQOqDCbZkTIaHcGVh3zCMHUWU=";
    svc.imports.lock().unwrap().insert(other.into(), "NON-REGISTRATA".into());
    let (m, svc) = manager(&server, svc).await;
    assert_eq!(m.import(ACCOUNT, Zeroizing::new(other.into())).await.unwrap_err().code, "import_key_unknown");
    // Il servizio dimentica la chiave sconosciuta.
    assert!(svc.identities.lock().unwrap().is_empty());
}

#[tokio::test]
async fn importazione_rifiutata_se_il_pc_e_gia_pronto() {
    let server = MockServer::start().await;
    keys(&server, json!([key(4, PUB, "Questo PC")])).await;
    let (m, _) = manager(&server, FakeService::with_identity(ACCOUNT, PUB)).await;
    let e = m.import(ACCOUNT, Zeroizing::new(PRIV.into())).await.unwrap_err();
    assert_eq!(e.code, "device_already_ready");
}

#[tokio::test]
async fn chiave_di_un_altro_utente_si_rigenera() {
    let server = MockServer::start().await;
    keys(&server, json!([])).await;
    Mock::given(method("POST")).and(path("/api/vpn/me/keys/")).and(body_json(json!({"key": PUB, "description": "PC"})))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({"detail": "in uso", "code": "key_in_use"})))
        .mount(&server).await;
    Mock::given(method("POST")).and(path("/api/vpn/me/keys/")).and(body_json(json!({"key": "GEN1", "description": "PC"})))
        .respond_with(ResponseTemplate::new(201).set_body_json(key(8, "GEN1", "PC")))
        .mount(&server).await;
    let (m, _) = manager(&server, FakeService::with_identity(ACCOUNT, PUB)).await;
    assert_eq!(m.setup(ACCOUNT, "PC").await.unwrap().public_key, "GEN1");
}
