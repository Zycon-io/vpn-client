//! Percorso completo e vero (non parte da solo): backend locale, `zycon-vpnd` vero
//! in un user+net namespace, WireGuard vero come server. Lo prepara e lo lancia
//! `scripts/e2e-tunnel/run.sh`, che imposta:
//!
//! - `ZYCON_IT_SERVER`, `ZYCON_IT_USER`, `ZYCON_IT_PASSWORD`, `ZYCON_IT_PROJECT`;
//! - `ZYCON_IT_VPND`: socket del servizio;
//! - `ZYCON_IT_SERVER_SYNC`: comando che, creata la connessione, ricompila il
//!   `server.conf` del progetto (quello che fa il manager quando nasce un peer).
//!
//! Login → dispositivo (`identity.ensure` + `POST /me/keys/`) → connessione nuova →
//! `.conf` col segnaposto → `tunnel.up` → handshake → «online» per il cloud → `down`.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::auth::LoginOutcome;
use crate::core::AppCore;
use crate::device::Ownership;
use crate::secrets::MemoryStore;
use crate::settings::{Settings, SettingsStore};
use crate::tunnel::Phase;
use crate::vpnd::{ProtoService, TunnelState, VpnService};

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("manca {name}"))
}

async fn wait_for(what: &str, secs: u64, mut check: impl AsyncFnMut() -> bool) {
    let start = Instant::now();
    while !check().await {
        assert!(start.elapsed() < Duration::from_secs(secs), "scaduto il tempo: {what}");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    println!("{what}: dopo {:.1} s", start.elapsed().as_secs_f32());
}

#[tokio::test]
#[ignore = "richiede backend locale, servizio e server WireGuard (scripts/e2e-tunnel/run.sh)"]
async fn it_tunnel_percorso_completo() {
    let project: u64 = env("ZYCON_IT_PROJECT").parse().unwrap();
    let settings = SettingsStore::in_memory(Settings { server_url: env("ZYCON_IT_SERVER"), ..Settings::default() });
    let svc = Arc::new(ProtoService::new(env("ZYCON_IT_VPND")));
    let core = AppCore::new(settings, Arc::new(MemoryStore::default()), svc.clone(), None);
    println!("servizio: {:?}", svc.hello().await.unwrap());

    let out = core.auth.login(&env("ZYCON_IT_USER"), &env("ZYCON_IT_PASSWORD")).await.unwrap();
    assert!(matches!(out, LoginOutcome::Done { .. }), "l'utente di prova deve essere esente dalla 2FA");
    let account = core.account().await.unwrap();
    let device = core.devices.setup(&account, "E2E tunnel reale").await.unwrap();
    println!("account {account}, chiave #{} {}", device.user_key_id, device.public_key);

    let name = format!("e2e-tunnel-{}", std::process::id());
    let created = core.create_connection(project, &name).await.unwrap();
    let page = core.connections(project).await.unwrap();
    let view = page.connections.iter().find(|c| c.connection.id == created.id).expect("connessione nuova in elenco");
    assert_eq!(view.ownership, Ownership::ThisDevice);
    assert!(view.can_connect, "{view:?}");
    let conf = core.api.connection_config(project, created.id).await.unwrap().config;
    println!("--- .conf dal backend ---\n{conf}---");
    assert!(conf.contains("PrivateKey = {{PRIV_KEY_PLACEHOLDER}}"), "il backend deve mandare il segnaposto");

    let sync = std::process::Command::new("sh").arg("-c").arg(env("ZYCON_IT_SERVER_SYNC"))
        .env("ZYCON_IT_PROJECT_ID", project.to_string()).status().unwrap();
    assert!(sync.success(), "ricompilazione del server.conf fallita");

    core.connect(project, created.id).await.unwrap();
    let st = svc.tunnel_status().await.unwrap();
    println!("tunnel.up: interfaccia {:?}, stato {:?}", st.interface, st.state);
    wait_for("handshake (servizio: up_connected)", 30, async || {
        core.refresh_status().await;
        core.tracker.snapshot().phase == Phase::Connected
    }).await;
    wait_for("il cloud vede il peer online", 60, async || {
        core.refresh_server_status().await;
        core.tracker.snapshot().server_connected == Some(true)
    }).await;
    let cloud = core.api.connections_status(project).await.unwrap().unwrap();
    let mine = cloud.iter().find(|s| s.id == created.id).unwrap();
    println!("cloud: {mine:?}");
    assert!(mine.is_connected && mine.on_server == Some(true));
    let snap = core.tracker.snapshot();
    println!("servizio: rx {} tx {} endpoint {:?}", snap.rx_bytes, snap.tx_bytes, snap.endpoint);
    assert!(snap.rx_bytes > 0 && snap.tx_bytes > 0);

    core.disconnect().await.unwrap();
    assert_eq!(svc.tunnel_status().await.unwrap().state, TunnelState::Down);
    assert_eq!(core.tracker.snapshot().phase, Phase::Down);
    println!("tunnel.down: ok");

    core.devices.revoke(&account, device.user_key_id).await.unwrap();
    core.logout(false).await.unwrap();
    println!("connessione {} ({name}) disabilitata dalla revoca della chiave", created.id);
}
