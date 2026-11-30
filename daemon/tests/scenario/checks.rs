//! Verifiche dello scenario: rifiuti del contratto, stato senza server, stato connesso.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use shared_proto::{Client, ClientError, ErrorCode, TunnelState};

use super::{ACCOUNT, DNS, LAN, SERVER_PORT, conf};
use crate::netns::{ServerNs, succeeds};

fn code<T: std::fmt::Debug>(r: Result<T, ClientError>) -> ErrorCode {
    match r {
        Err(ClientError::Daemon(e)) => e.code,
        other => panic!("atteso un errore del servizio, avuto {other:?}"),
    }
}

pub fn refusals(c: &mut Client, server_pub: &str) {
    let good = conf(server_pub, SERVER_PORT);
    let post_up = good.replace(&format!("DNS = {DNS}\n"), "PostUp = touch /tmp/zycon-pwned\n");
    assert_ne!(post_up, good);
    assert_eq!(code(c.tunnel_up(ACCOUNT, 12, &post_up)), ErrorCode::ConfRejected);
    let real_key = good.replace("{{PRIV_KEY_PLACEHOLDER}}", "yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=");
    assert_eq!(code(c.tunnel_up(ACCOUNT, 12, &real_key)), ErrorCode::ConfHasPrivateKey);
    assert_eq!(code(c.tunnel_up("altro.host#1", 12, &good)), ErrorCode::NoIdentity);
    assert_eq!(code(c.tunnel_up(ACCOUNT, 99_999_999_999, &good)), ErrorCode::BadRequest);
    assert_eq!(code(c.identity_get("senza-cancelletto")), ErrorCode::BadRequest);
    assert!(!Path::new("/tmp/zycon-pwned").exists());
    assert_eq!(c.tunnel_status().unwrap().state, TunnelState::Down);
}

/// Endpoint su una porta dove nessuno risponde: tunnel su, nessun handshake.
pub fn waiting_without_server(c: &mut Client, server_pub: &str) {
    let up = c.tunnel_up(ACCOUNT, 7, &conf(server_pub, SERVER_PORT + 1)).unwrap();
    assert_eq!(up.interface, "zycon7");
    assert!(succeeds("ip", &["link", "show", "zycon7"]));
    std::thread::sleep(std::time::Duration::from_secs(2));
    let st = c.tunnel_status().unwrap();
    assert_eq!(st.state, TunnelState::UpWaiting);
    assert_eq!(st.latest_handshake_unix, None);
    assert_eq!(st.connection_id, Some(7));
    assert_eq!(code(c.tunnel_up(ACCOUNT, 8, &conf(server_pub, SERVER_PORT))), ErrorCode::AlreadyUp);
    c.tunnel_down().unwrap();
    assert!(!succeeds("ip", &["link", "show", "zycon7"]));
}

pub fn connected(c: &mut Client, server: &ServerNs) {
    let st = c.tunnel_status().unwrap();
    assert_eq!(st.interface.as_deref(), Some("zycon12"));
    assert_eq!(st.connection_id, Some(12));
    assert_eq!(st.endpoint.as_deref(), Some("10.250.0.2:51820"));
    assert!(st.latest_handshake_unix.is_some());
    assert!(st.rx_bytes > 0 && st.tx_bytes > 0, "{st:?}");
    assert_eq!(st.skipped_routes, [LAN], "la rete della LAN va saltata e riportata");
    let route = crate::netns::run("ip", &["route", "show", "dev", "zycon12"]);
    assert!(route.contains("10.99.0.0/24"), "rotte: {route}");
    assert!(!route.contains(LAN), "rotta della LAN nel tunnel: {route}");
    let lan = crate::netns::run("ip", &["route", "get", "10.250.0.2"]);
    assert!(lan.contains("dev vc"), "la LAN non passa più dalla sua interfaccia: {lan}");
    let server_hs = server.run("wg", &["show", "wgs", "latest-handshakes"]);
    assert!(!server_hs.ends_with("\t0"), "il server non ha visto l'handshake: {server_hs}");
    assert!(succeeds("ping", &["-c", "1", "-W", "2", "10.99.0.1"]), "ping nel tunnel fallito");
}

pub fn key_file(dir: &Path) {
    let user_dir = dir.join("state/keys/0");
    let entries: Vec<_> = std::fs::read_dir(&user_dir).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(std::fs::metadata(&entries[0]).unwrap().permissions().mode() & 0o777, 0o600);
}
