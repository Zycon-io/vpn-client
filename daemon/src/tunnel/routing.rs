//! Quali peer passare alle rotte della libreria.

use defguard_wireguard_rs::peer::Peer;

fn is_default(peer: &Peer) -> bool {
    peer.allowed_ips.iter().any(|a| a.address.is_unspecified() && a.cidr == 0)
}

/// Peer da passare a `configure_peer_routing`. La libreria aggiunge, per ogni peer con
/// Endpoint, una rotta /32 verso l'endpoint via il gateway predefinito (o una blackhole se
/// non c'è) e su Linux non la toglie più: senza Endpoint aggiunge solo le rotte degli
/// AllowedIPs. Serve solo su macOS con tunnel completo (0/1 + 128/1 come `wg-quick`),
/// altrimenti il traffico cifrato verso l'endpoint finirebbe nel tunnel stesso.
pub fn routing_peers(peers: &[Peer]) -> (Vec<Peer>, Vec<String>) {
    if cfg!(target_os = "macos") && peers.iter().any(is_default) {
        let endpoints = peers.iter().filter_map(|p| p.endpoint.map(|e| e.to_string())).collect();
        return (peers.to_vec(), endpoints);
    }
    let stripped = peers.iter().cloned().map(|mut p| {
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
        let (routing, endpoints) = routing_peers(&[p]);
        assert!(routing[0].endpoint.is_none());
        assert_eq!(routing[0].allowed_ips.len(), 2);
        assert!(endpoints.is_empty());
    }
}
