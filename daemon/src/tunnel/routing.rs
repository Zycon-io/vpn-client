//! Quali peer passare alle rotte della libreria.

use defguard_wireguard_rs::{net::IpAddrMask, peer::Peer};

use super::prefix;

fn is_default(peer: &Peer) -> bool {
    peer.allowed_ips.iter().any(|a| a.address.is_unspecified() && a.cidr == 0)
}

/// Peer da passare a `configure_peer_routing`. La libreria aggiunge, per ogni peer con
/// Endpoint, una rotta /32 verso l'endpoint via il gateway predefinito (o una blackhole se
/// non c'è) e su Linux non la toglie più: senza Endpoint aggiunge solo le rotte degli
/// AllowedIPs. Serve solo su macOS con tunnel completo (0/1 + 128/1 come `wg-quick`),
/// altrimenti il traffico cifrato verso l'endpoint finirebbe nel tunnel stesso.
///
/// Gli AllowedIPs in `skipped` (reti che coincidono con la LAN, vedi `lan.rs`) non diventano
/// rotte; la configurazione WireGuard dei peer resta quella del `.conf`.
pub fn routing_peers(peers: &[Peer], skipped: &[IpAddrMask]) -> (Vec<Peer>, Vec<String>) {
    let routed = peers.iter().cloned().map(|mut p| {
        p.allowed_ips.retain(|a| !skipped.contains(&prefix::network(a.address, a.cidr)));
        p
    });
    if cfg!(target_os = "macos") && peers.iter().any(is_default) {
        let endpoints = peers.iter().filter_map(|p| p.endpoint.map(|e| e.to_string())).collect();
        return (routed.collect(), endpoints);
    }
    let stripped = routed.map(|mut p| {
        p.endpoint = None;
        p
    });
    (stripped.collect(), Vec::new())
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
    use defguard_wireguard_rs::key::Key;

    use super::*;

    #[test]
    fn niente_rotte_verso_l_endpoint() {
        let mut p = Peer::new(Key::generate().public_key());
        p.endpoint = Some("192.0.2.1:51820".parse().unwrap());
        p.set_allowed_ips(vec!["0.0.0.0/0".parse().unwrap(), "10.0.0.0/8".parse().unwrap()]);
        let (routing, endpoints) = routing_peers(&[p], &[]);
        assert!(routing[0].endpoint.is_none());
        assert_eq!(routing[0].allowed_ips.len(), 2);
        assert!(endpoints.is_empty());
    }

    #[test]
    fn niente_rotte_per_le_reti_saltate() {
        let mut p = Peer::new(Key::generate().public_key());
        let allowed = ["10.56.210.0/24", "192.168.1.0/24", "10.56.210.1/32"];
        p.set_allowed_ips(allowed.iter().map(|s| s.parse().unwrap()).collect());
        let (routing, _) = routing_peers(&[p.clone()], &["192.168.1.0/24".parse().unwrap()]);
        let left: Vec<String> = routing[0].allowed_ips.iter().map(ToString::to_string).collect();
        assert_eq!(left, ["10.56.210.0/24", "10.56.210.1/32"]);
        assert_eq!(p.allowed_ips.len(), 3, "il peer WireGuard non cambia");
    }
}
