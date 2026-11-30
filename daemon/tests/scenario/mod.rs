//! Lo scenario eseguito dentro il namespace: rete, server WireGuard, servizio, client.

mod checks;

use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::Duration;

use shared_proto::{Client, TunnelState};

use crate::netns::{DaemonProc, ServerNs, run, wait_until};

pub const ACCOUNT: &str = "console.zycon.io#42";
pub const SERVER_PORT: u16 = 51820;

/// `.conf` come quelli del manager su un tunnel parziale: DNS pubblico che il tunnel non porta
/// (non va applicato) e, fra gli AllowedIPs, la rete della veth (la «LAN» del client: non va
/// instradata, altrimenti anche l'endpoint finirebbe nel tunnel).
pub fn conf(server_pub: &str, port: u16) -> String {
    format!(
        "[Interface]\nAddress = 10.99.0.2/32\nPrivateKey = {{{{PRIV_KEY_PLACEHOLDER}}}}\nDNS = {DNS}\n\n\
         [Peer]\nPublicKey = {server_pub}\nEndpoint = 10.250.0.2:{port}\n\
         AllowedIPs = 10.99.0.0/24, {LAN}\nPersistentKeepalive = 1\n"
    )
}

pub const DNS: &str = "8.8.8.8, 8.8.4.4";
pub const LAN: &str = "10.250.0.0/24";

/// veth fra i due namespace: 10.250.0.1 (client) ⇄ 10.250.0.2 (server). Rotta della LAN con
/// metrica 600 come quella che NetworkManager dà al Wi-Fi: una rotta del tunnel (metrica 0) per
/// la stessa rete vincerebbe.
fn wire(server: &ServerNs) {
    run("ip", &["link", "set", "lo", "up"]);
    run("ip", &["link", "add", "vc", "type", "veth", "peer", "name", "vs", "netns", server.pid()]);
    run("ip", &["addr", "add", "10.250.0.1/24", "dev", "vc", "metric", "600"]);
    run("ip", &["link", "set", "vc", "up"]);
    server.run("ip", &["link", "set", "lo", "up"]);
    server.run("ip", &["addr", "add", "10.250.0.2/24", "dev", "vs"]);
    server.run("ip", &["link", "set", "vs", "up"]);
}

/// Peer WireGuard del kernel nel namespace del server; restituisce la sua pubblica.
///
/// La privata arriva a `wg` su una pipe (`/dev/stdin`), non da un file in `/tmp`: Ubuntu 25.04+
/// installa il profilo AppArmor `/etc/apparmor.d/wg` (attaccato a `/usr/bin/wg`) che concede solo
/// `/etc/wireguard/`, e `fopen` del file temporaneo fallisce con «Permission denied». Le pipe non
/// sono mediate per percorso da AppArmor (pipefs è `SB_NOUSER`).
fn wg_server(server: &ServerNs, client_pub: &str) -> String {
    let private = run("wg", &["genkey"]) + "\n";
    let public = server.run_with_stdin("wg", &["pubkey"], &private);
    server.run("ip", &["link", "add", "wgs", "type", "wireguard"]);
    let port = SERVER_PORT.to_string();
    let args = ["set", "wgs", "private-key", "/dev/stdin", "listen-port", &port];
    server.run_with_stdin("wg", &args, &private);
    server.run("wg", &["set", "wgs", "peer", client_pub, "allowed-ips", "10.99.0.2/32"]);
    server.run("ip", &["addr", "add", "10.99.0.1/24", "dev", "wgs"]);
    server.run("ip", &["link", "set", "wgs", "up"]);
    let configured = server.run("wg", &["show", "wgs", "public-key"]);
    assert_eq!(configured, public, "la privata letta da wg non è quella generata");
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
    let server_pub = wg_server(&server, &ensured.public_key);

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
