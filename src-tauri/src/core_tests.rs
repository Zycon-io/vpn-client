//! Connessione e connessioni viste dall'app, con server e servizio finti.

use std::sync::Arc;

use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::core::AppCore;
use crate::device::Ownership;
use crate::secrets::{MemoryStore, Tokens};
use crate::settings::{DeviceRecord, Settings, SettingsStore};
use crate::tunnel::Phase;
use crate::vpnd::fake::FakeService;

const CONF: &str = "[Interface]\nPrivateKey = {{PRIV_KEY_PLACEHOLDER}}\nAddress = 10.0.0.2/32\n";

fn conn(id: u64, key: Option<&str>) -> serde_json::Value {
    json!({"id": id, "uuid": format!("u{id}"), "identifier": format!("c{id}"),
           "registration_number": null, "vpn_client_ip_address": "10.0.0.2",
           "connection_type": "client", "connection_enabled": true, "has_config": key.is_some(),
           "is_host": false, "is_guest": false, "client_public_key": key, "user_key_id": 2})
}

async fn setup() -> (MockServer, AppCore, Arc<FakeService>) {
    let server = MockServer::start().await;
    let get = |p: &str, body: serde_json::Value| Mock::given(method("GET")).and(path(p.to_owned()))
        .respond_with(ResponseTemplate::new(200).set_body_json(body));
    get("/api/vpn/me/", json!({"id": 7, "username": "mario"})).mount(&server).await;
    get("/api/vpn/projects/", json!([{"id": 3, "uuid": "p", "identifier": "Impianto",
        "position": null, "vpn_server_endpoint": "vpn", "vpn_server_port": 51820,
        "vpn_server_network": "10.0.0.0/24", "vpn_server_created": true}])).mount(&server).await;
    get("/api/vpn/projects/3/connections/", json!([conn(1, Some("MIA")), conn(2, Some("ALTRA")), conn(5, None)]))
        .mount(&server).await;
    get("/api/vpn/projects/3/connections/1/config/", json!({"config": CONF, "filename": "c1.conf"}))
        .mount(&server).await;

    let account = format!("{}#7", crate::api::server_url::host_part(&server.uri()));
    let svc = Arc::new(FakeService::with_identity(&account, "MIA"));
    let mut settings = Settings { server_url: server.uri(), ..Settings::default() };
    settings.devices.insert(account, DeviceRecord { name: "PC".into(), public_key: "MIA".into(), user_key_id: 2 });
    let core = AppCore::new(SettingsStore::in_memory(settings), Arc::new(MemoryStore::default()), svc.clone(), None);
    core.api.session.set(&server.uri(), Tokens { access: "A".into(), refresh: "R".into() }).await.unwrap();
    core.auth.restore().await.unwrap();
    (server, core, svc)
}

#[tokio::test]
async fn connessioni_con_proprietario() {
    let (_server, core, _) = setup().await;
    let page = core.connections(3).await.unwrap();
    let kinds: Vec<_> = page.connections.iter().map(|c| (c.connection.id, c.ownership, c.can_connect)).collect();
    assert_eq!(kinds, vec![(1, Ownership::ThisDevice, true), (2, Ownership::OtherDevice, false), (5, Ownership::NotMine, false)]);
    assert!(!page.ownership_unknown);
}

#[tokio::test]
async fn connette_col_conf_del_server_e_disconnette() {
    let (_server, core, svc) = setup().await;
    *svc.skipped_routes.lock().unwrap() = vec!["192.168.1.0/24".into()];
    core.connect(3, 1).await.unwrap();
    let (_, id, conf) = svc.tunnel.lock().unwrap().clone().unwrap();
    assert_eq!((id, conf.as_str()), (1, CONF));
    let snap = core.tracker.snapshot();
    assert_eq!(snap.phase, Phase::Waiting);
    assert_eq!(snap.skipped_routes, ["192.168.1.0/24"]);
    assert_eq!(snap.active.unwrap().project_name, "Impianto");
    assert_eq!(core.settings.get().last_connection.unwrap().connection_id, 1);
    core.disconnect().await.unwrap();
    assert_eq!(core.tracker.snapshot().phase, Phase::Down);
}

/// `tunnel.up` fallito (prova reale: DNS rifiutato): la connessione non resta «attiva»,
/// altrimenti il ciclo di stato continuerebbe a chiedere al cloud di una connessione giù
/// e l'uscita abbasserebbe un tunnel che non c'è.
#[tokio::test]
async fn tunnel_up_fallito_non_lascia_una_connessione_attiva() {
    let (server, core, svc) = setup().await;
    Mock::given(method("GET")).and(path("/api/vpn/projects/3/connections/status/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"connections": []})))
        .expect(0).mount(&server).await;
    *svc.fail_up.lock().unwrap() = Some("tunnel_failed");
    assert_eq!(core.connect(3, 1).await.unwrap_err().code, "tunnel_failed");
    assert!(core.tracker.active().is_none());
    assert!(core.settings.get().last_connection.is_none());
    core.refresh_server_status().await;
    assert_eq!(core.tracker.snapshot().phase, Phase::Down);
}

#[tokio::test]
async fn rifiuta_la_connessione_di_un_altro_dispositivo() {
    let (_server, core, svc) = setup().await;
    assert_eq!(core.connect(3, 2).await.unwrap_err().code, "other_device");
    assert!(svc.tunnel.lock().unwrap().is_none());
}

#[tokio::test]
async fn nuova_connessione_usa_la_chiave_di_questo_pc_e_limite_del_piano() {
    let (server, core, _) = setup().await;
    Mock::given(method("POST")).and(path("/api/vpn/projects/3/connections/create/"))
        .and(body_json(json!({"identifier": "Portatile", "user_key_id": 2})))
        .respond_with(ResponseTemplate::new(201).set_body_json(conn(9, Some("MIA"))))
        .up_to_n_times(1).mount(&server).await;
    Mock::given(method("POST")).and(path("/api/vpn/projects/3/connections/create/"))
        .respond_with(ResponseTemplate::new(403).set_body_json(
            json!({"detail": "Limite raggiunto", "code": "plan_limit_reached"})))
        .mount(&server).await;
    assert_eq!(core.create_connection(3, " Portatile ").await.unwrap().id, 9);
    assert_eq!(core.create_connection(3, "Altro").await.unwrap_err().code, "plan_limit_reached");
}

#[tokio::test]
async fn uscita_abbassa_il_tunnel_e_chiama_il_server() {
    let (server, core, svc) = setup().await;
    Mock::given(method("POST")).and(path("/api/vpn/auth/logout/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"detail": "ok"})))
        .expect(1).mount(&server).await;
    core.connect(3, 1).await.unwrap();
    core.logout(false).await.unwrap();
    assert!(svc.tunnel.lock().unwrap().is_none());
    // La chiave resta nel servizio legata al vecchio account.
    assert_eq!(svc.identities.lock().unwrap().len(), 1);
    assert!(core.auth.user().await.is_none());
}
