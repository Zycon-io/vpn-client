//! Sottoreti locali su Linux e macOS con `getifaddrs(3)`: indirizzo e maschera di ogni
//! interfaccia attiva.

use std::net::IpAddr;

use defguard_wireguard_rs::net::IpAddrMask;
use nix::ifaddrs::getifaddrs;
use nix::net::if_::InterfaceFlags;
use nix::sys::socket::SockaddrStorage;

use super::OWN_PREFIX;
use crate::tunnel::prefix;

fn ip(addr: &SockaddrStorage) -> Option<IpAddr> {
    if let Some(v4) = addr.as_sockaddr_in() {
        return Some(IpAddr::V4(v4.ip()));
    }
    addr.as_sockaddr_in6().map(|v6| IpAddr::V6(v6.ip()))
}

/// Bit a uno della maschera (contigui per costruzione).
fn mask_len(mask: IpAddr) -> u8 {
    let ones = match mask {
        IpAddr::V4(m) => u32::from(m).leading_ones(),
        IpAddr::V6(m) => u128::from(m).leading_ones(),
    };
    ones as u8
}

pub fn local_subnets() -> Result<Vec<IpAddrMask>, String> {
    let mut out = Vec::new();
    for ifa in getifaddrs().map_err(|e| format!("getifaddrs: {e}"))? {
        let up = ifa.flags.contains(InterfaceFlags::IFF_UP);
        if !up || ifa.flags.contains(InterfaceFlags::IFF_LOOPBACK) || ifa.interface_name.starts_with(OWN_PREFIX) {
            continue;
        }
        let (Some(addr), Some(mask)) = (ifa.address.as_ref().and_then(ip), ifa.netmask.as_ref().and_then(ip)) else {
            continue;
        };
        if addr.is_ipv4() != mask.is_ipv4() {
            continue;
        }
        let net = prefix::network(addr, mask_len(mask));
        if !out.contains(&net) {
            out.push(net);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lunghezza_della_maschera() {
        assert_eq!(mask_len("255.255.255.0".parse().unwrap()), 24);
        assert_eq!(mask_len("255.255.255.255".parse().unwrap()), 32);
        assert_eq!(mask_len("ffff:ffff:ffff:ffff::".parse().unwrap()), 64);
        assert_eq!(mask_len("0.0.0.0".parse().unwrap()), 0);
    }
}
