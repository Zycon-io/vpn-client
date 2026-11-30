//! Prova contro l'ambiente di test locale del backend (non parte da sola):
//!
//! ```sh
//! ZYCON_IT_SERVER=http://localhost:18000 ZYCON_IT_USER=<utente> ZYCON_IT_PASSWORD=<password> \
//!   cargo test -p zycon-vpn it_backend -- --ignored --nocapture
//! ```
//!
//! Il servizio è finto (`FakeService`) con una chiave WireGuard vera generata qui:
//! il resto (login, profilo, progetti, chiavi, connessioni, refresh, logout) è il server reale.

use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use rand::RngCore;

use crate::auth::LoginOutcome;
use crate::core::AppCore;
use crate::device::DeviceStatus;
use crate::secrets::MemoryStore;
use crate::settings::{Settings, SettingsStore};
use crate::vpnd::fake::FakeService;

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("manca {name}"))
}

#[tokio::test]
#[ignore = "richiede il backend locale (ZYCON_IT_SERVER)"]
async fn it_backend_flusso_completo() {
    let server = env("ZYCON_IT_SERVER");
    // Pubblica casuale di 32 byte (formato WireGuard): qui il servizio è finto.
    let mut raw = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut raw);
    let public = STANDARD.encode(raw);

    let settings = SettingsStore::in_memory(Settings { server_url: server.clone(), ..Settings::default() });
    let svc = Arc::new(FakeService::default());
    let core = AppCore::new(settings, Arc::new(MemoryStore::default()), svc.clone(), None);

    let providers = core.api.providers().await.unwrap();
    println!("provider: {providers:?}");
    let out = core.auth.login(&env("ZYCON_IT_USER"), &env("ZYCON_IT_PASSWORD")).await.unwrap();
    let LoginOutcome::Done { user } = out else { panic!("l'utente di prova deve essere esente dalla 2FA") };
    println!("utente: {} ({})", user.username, user.company_name);
    let account = core.account().await.unwrap();
    svc.identities.lock().unwrap().insert(account.clone(), public.clone());

    match core.devices.status(&account).await.unwrap() {
        DeviceStatus::NeedsSetup { .. } => {}
        other => panic!("chiave nuova, atteso needs_setup: {other:?}"),
    }
    let device = core.devices.setup(&account, "Prova automatica client Tauri").await.unwrap();
    println!("chiave registrata: #{}", device.user_key_id);
    assert!(matches!(core.devices.status(&account).await.unwrap(), DeviceStatus::Ready { .. }));
    let list = core.devices.list(&account).await.unwrap();
    assert_eq!(list.iter().filter(|d| d.this_device).count(), 1);

    for p in core.projects().await.unwrap() {
        let page = core.connections(p.id).await.unwrap();
        let summary: Vec<_> = page.connections.iter().map(|c| (c.connection.id, c.ownership)).collect();
        println!("progetto {} «{}»: {:?} (dispositivo ignoto: {})", p.id, p.identifier, summary, page.ownership_unknown);
    }

    // Refresh con rotazione: il token di accesso viene forzato a uno non valido.
    let origin = core.api.origin();
    let refresh = core.api.session.refresh_token().await.unwrap();
    let bogus = crate::secrets::Tokens { access: "non-valido".into(), refresh: refresh.clone() };
    core.api.session.set(&origin, bogus).await.unwrap();
    core.api.me().await.expect("refresh automatico");
    assert_ne!(core.api.session.refresh_token().await.unwrap(), refresh, "refresh ruotato");

    match core.devices.revoke(&account, device.user_key_id).await {
        Ok(()) => println!("revoca dispositivo: ok"),
        Err(e) => println!("revoca dispositivo: {} (backend senza DELETE?)", e.code),
    }

    let old_refresh = core.api.session.refresh_token().await.unwrap();
    core.logout(false).await.unwrap();
    // Dopo il logout il server non accetta più il refresh.
    core.api.session.set(&origin, crate::secrets::Tokens { access: "x".into(), refresh: old_refresh }).await.unwrap();
    let err = core.api.me().await.unwrap_err();
    println!("dopo il logout: {} {:?}", err.code, err.detail);
    assert_eq!(err.code, "session_expired");
}
