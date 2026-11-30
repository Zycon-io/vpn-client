//! Da `Host` (dati letti dall'interfaccia) a `TunnelStatus` del contratto.

use std::time::{SystemTime, UNIX_EPOCH};

use defguard_wireguard_rs::host::Host;
use shared_proto::{TunnelState, TunnelStatus};

fn unix_secs(t: SystemTime) -> Option<u64> {
    t.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs()).filter(|&s| s > 0)
}

/// Con più peer: handshake più recente, traffico sommato, endpoint del peer più recente.
pub fn from_host(host: &Host, interface: &str, connection_id: u64) -> TunnelStatus {
    let mut latest: Option<u64> = None;
    let mut endpoint = None;
    let (mut rx, mut tx) = (0u64, 0u64);
    for peer in host.peers.values() {
        rx = rx.saturating_add(peer.rx_bytes);
        tx = tx.saturating_add(peer.tx_bytes);
        let hs = peer.last_handshake.and_then(unix_secs);
        if endpoint.is_none() || hs > latest {
            endpoint = peer.endpoint.map(|e| e.to_string());
        }
        latest = latest.max(hs);
    }
    let now = unix_secs(SystemTime::now()).unwrap_or(0);
    TunnelStatus {
        state: TunnelState::from_handshake(latest, now),
        interface: Some(interface.to_owned()),
        connection_id: Some(connection_id),
        latest_handshake_unix: latest,
        rx_bytes: rx,
        tx_bytes: tx,
        endpoint,
        skipped_routes: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use defguard_wireguard_rs::{key::Key, peer::Peer};

    use super::*;

    #[test]
    fn stato_dall_handshake() {
        let mut host = Host::new(0, Key::generate());
        let mut peer = Peer::new(Key::generate().public_key());
        peer.last_handshake = Some(UNIX_EPOCH);
        peer.rx_bytes = 10;
        host.peers.insert(peer.public_key.clone(), peer.clone());
        let s = from_host(&host, "zycon7", 7);
        assert_eq!(s.state, TunnelState::UpWaiting);
        assert_eq!(s.latest_handshake_unix, None);
        assert_eq!(s.rx_bytes, 10);

        peer.last_handshake = Some(SystemTime::now() - Duration::from_secs(5));
        peer.endpoint = Some("192.0.2.1:51820".parse().unwrap());
        host.peers.insert(peer.public_key.clone(), peer);
        let s = from_host(&host, "zycon7", 7);
        assert_eq!(s.state, TunnelState::UpConnected);
        assert_eq!(s.endpoint.as_deref(), Some("192.0.2.1:51820"));
        assert_eq!(s.interface.as_deref(), Some("zycon7"));
    }
}
