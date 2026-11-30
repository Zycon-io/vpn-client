//! Tunnel vero senza root: il test si riesegue dentro `unshare --user --map-root-user --net`
//! (root solo nel proprio user namespace), crea un secondo namespace con un peer WireGuard
//! del kernel che fa da «server», collegato da una coppia veth, e pilota `zycon-vpnd`
//! attraverso il socket con il client di `shared-proto`.
//!
//! Requisiti: Linux con modulo `wireguard`, user namespace non privilegiati abilitati
//! (Ubuntu 24.04: `sysctl kernel.apparmor_restrict_unprivileged_userns=0`), `ip`, `wg`,
//! `unshare`, `nsenter`, `ping`.
#![cfg(target_os = "linux")]

mod netns;
mod scenario;

use std::process::Command;

const INNER: &str = "ZYCON_NETNS_INNER";

#[test]
fn tunnel_reale_in_namespace() {
    if std::env::var_os(INNER).is_some() {
        scenario::execute();
        return;
    }
    let exe = std::env::current_exe().unwrap();
    let status = Command::new("unshare")
        .args(["--user", "--map-root-user", "--net", "--"])
        .arg(exe)
        .args(["--exact", "tunnel_reale_in_namespace", "--nocapture", "--test-threads=1"])
        .env(INNER, "1")
        .status()
        .expect("unshare non trovato (util-linux)");
    assert!(
        status.success(),
        "scenario fallito o user namespace non disponibili (vedi l'output sopra; \
         su Ubuntu 24.04: sudo sysctl -w kernel.apparmor_restrict_unprivileged_userns=0)"
    );
}
