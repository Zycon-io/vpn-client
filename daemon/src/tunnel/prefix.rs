//! Reti IP (indirizzo/prefisso): appartenenza di un indirizzo, inclusione fra reti.

use std::net::IpAddr;

use defguard_wireguard_rs::net::IpAddrMask;

/// Indirizzo come intero e numero di bit della sua famiglia.
fn bits(addr: IpAddr) -> (u128, u32) {
    match addr {
        IpAddr::V4(a) => (u128::from(u32::from(a)), 32),
        IpAddr::V6(a) => (u128::from(a), 128),
    }
}

/// `addr` appartiene a `net` (famiglie diverse: no).
pub fn contains(net: &IpAddrMask, addr: IpAddr) -> bool {
    let ((n, width), (a, other)) = (bits(net.address), bits(addr));
    if width != other {
        return false;
    }
    let host_bits = width - u32::from(net.cidr).min(width);
    n.checked_shr(host_bits).unwrap_or(0) == a.checked_shr(host_bits).unwrap_or(0)
}

/// `inner` è tutta dentro `outer` (uguale o più specifica).
pub fn within(inner: &IpAddrMask, outer: &IpAddrMask) -> bool {
    inner.cidr >= outer.cidr && contains(outer, inner.address)
}

/// `0.0.0.0/0` o `::/0`.
pub fn is_default(net: &IpAddrMask) -> bool {
    net.cidr == 0
}

/// Rete di `addr` con il prefisso `cidr` (bit d'host azzerati; prefisso oltre la famiglia ridotto).
pub fn network(addr: IpAddr, cidr: u8) -> IpAddrMask {
    let width = bits(addr).1 as u8;
    IpAddrMask::new(addr, cidr.min(width)).normalized()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(s: &str) -> IpAddrMask {
        s.parse().unwrap()
    }

    #[test]
    fn appartenenza_e_inclusione() {
        assert!(contains(&net("10.56.210.0/24"), "10.56.210.1".parse().unwrap()));
        assert!(!contains(&net("10.56.210.0/24"), "8.8.8.8".parse().unwrap()));
        assert!(contains(&net("0.0.0.0/0"), "8.8.8.8".parse().unwrap()));
        assert!(!contains(&net("0.0.0.0/0"), "2001:db8::1".parse().unwrap()));
        assert!(contains(&net("::/0"), "2001:db8::1".parse().unwrap()));
        assert!(contains(&net("10.56.210.1/32"), "10.56.210.1".parse().unwrap()));
        assert!(within(&net("192.168.1.0/24"), &net("192.168.1.0/24")));
        assert!(within(&net("192.168.1.128/25"), &net("192.168.1.0/24")));
        assert!(!within(&net("192.168.0.0/16"), &net("192.168.1.0/24")));
        assert!(is_default(&net("::/0")) && !is_default(&net("10.0.0.0/8")));
    }

    #[test]
    fn rete_dall_indirizzo() {
        assert_eq!(network("192.168.1.23".parse().unwrap(), 24), net("192.168.1.0/24"));
        assert_eq!(network("fe80::1:2".parse().unwrap(), 64), net("fe80::/64"));
        assert_eq!(network("10.1.2.3".parse().unwrap(), 0), net("0.0.0.0/0"));
        assert_eq!(network("10.1.2.3".parse().unwrap(), 32), net("10.1.2.3/32"));
    }
}
