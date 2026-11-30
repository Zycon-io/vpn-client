//! Lo scenario eseguito dentro il namespace: rete, server WireGuard, servizio, client.

mod checks;

use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::Duration;

use shared_proto::{Client, TunnelState};

use crate::netns::{DaemonProc, ServerNs, run, wait_until};

pub const ACCOUNT: &str = "console.zycon.io#42";
pub const SERVER_PORT: u16 = 51820;

pub fn conf(server_pub: &str, port: u16) -> String {
    format!(
        "[Interface]\nAddress = 10.99.0.2/32\nPrivateKey = {{{{PRIV_KEY_PLACEHOLDER}}}}\nDNS = \n\n\
         [Peer]\nPublicKey = {server_pub}\nEndpoint = 10.250.0.2:{port}\n\
         AllowedIPs = 10.99.0.0/24\nPersistentKeepalive = 1\n"
    )
}

/// veth fra i due namespace: 10.250.0.1 (client) ⇄ 10.250.0.2 (server).
fn wire(server: &ServerNs) {
    run("ip", &["link", "set", "lo", "up"]);
    run("ip", &["link", "add", "vc", "type", "veth", "peer", "name", "vs", "netns", server.pid()]);
    run("ip", &["addr", "add", "10.250.0.1/24", "dev", "vc"]);
    run("ip", &["link", "set", "vc", "up"]);
    server.run("ip", &["link", "set", "lo", "up"]);
    server.run("ip", &["addr", "add", "10.250.0.2/24", "dev", "vs"]);
    server.run("ip", &["link", "set", "vs", "up"]);
}

/// Peer WireGuard del kernel nel namespace del server; restituisce la sua pubblica.
fn wg_server(server: &ServerNs, dir: &std::path::Path, client_pub: &str) -> String {
    let key_path = dir.join("server.key");
    std::fs::write(&key_path, run("wg", &["genkey"]) + "\n").unwrap();
    std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600)).unwrap();
    let public = server.run("sh", &["-c", &format!("wg pubkey < {}", key_path.display())]);
    server.run("ip", &["link", "add", "wgs", "type", "wireguard"]);
    let port = SERVER_PORT.to_string();
    server.run("wg", &["set", "wgs", "private-key", key_path.to_str().unwrap(), "listen-port", &port]);
    server.run("wg", &["set", "wgs", "peer", client_pub, "allowed-ips", "10.99.0.2/32"]);
    server.run("ip", &["addr", "add", "10.99.0.1/24", "dev", "wgs"]);
    server.run("ip", &["link", "set", "wgs", "up"]);
    public
}

pub fn execute() {
    let dir = tempfile::tempdir().unwrap();
    let server = ServerNs::spawn();
    wire(&server);
    let daemon = DaemonProc::start(dir.path(), "root");
    let mode = std::fs::metadata(&daemon.socket).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o660, "permessi del socket");
    let mut c = Client::connect(daemon.socket.to_str().unwrap()).unwrap();
    assert_eq!(c.hello().unwrap().platform, "linux");

    let ensured = c.identity_ensure(ACCOUNT).unwrap();
    assert!(ensured.created);
    assert!(!c.identity_ensure(ACCOUNT).unwrap().created);
    let server_pub = wg_server(&server, dir.path(), &ensured.public_key);

    checks::refusals(&mut c, &server_pub);
    checks::waiting_without_server(&mut c, &server_pub);

    let up = c.tunnel_up(ACCOUNT, 12, &conf(&server_pub, SERVER_PORT)).unwrap();
    assert_eq!(up.interface, "zycon12");
    let _ = Command::new("ping").args(["-c", "3", "-i", "0.3", "-W", "1", "10.99.0.1"]).status();
    wait_until("up_connected", Duration::from_secs(15), || {
        c.tunnel_status().unwrap().state == TunnelState::UpConnected
    });
    checks::connected(&mut c, &server);

    c.tunnel_down().unwrap();
    c.tunnel_down().unwrap();
    assert_eq!(c.tunnel_status().unwrap().state, TunnelState::Down);
    assert!(!crate::netns::succeeds("ip", &["link", "show", "zycon12"]));

    checks::key_file(dir.path());
    let socket = daemon.socket.clone();
    assert!(daemon.stop(), "uscita non pulita di zycon-vpnd");
    assert!(!socket.exists(), "socket non rimosso all'uscita");
}
