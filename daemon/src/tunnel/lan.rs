//! Reti del progetto che coincidono con la rete locale.
//!
//! Se un AllowedIPs è uguale a (o dentro) una sottorete collegata direttamente a un'interfaccia
//! che non è un tunnel Zycon (Wi-Fi a 192.168.1.0/24, progetto con 192.168.1.0/24), la sua rotta
//! nel tunnel è almeno specifica quanto quella della LAN e taglia fuori la rete locale (router,
//! stampanti, a volte il gateway stesso). Quelle reti non si instradano nel tunnel e si
//! riportano nello stato. Una rete del progetto *più ampia* della LAN (192.168.0.0/16) invece si
//! instrada: la rotta della LAN, più specifica, continua a vincere.
//!
//! Il controllo si fa quando si alza il tunnel, prima di creare l'interfaccia.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use defguard_wireguard_rs::net::IpAddrMask;

use super::prefix;

/// Prefisso dei nomi delle nostre interfacce (Linux, Windows): non contano come LAN.
pub const OWN_PREFIX: &str = "zycon";

/// Sottoreti collegate direttamente alle interfacce attive (niente loopback, niente nostri
/// tunnel). Se il sistema non le dà, nessuna rotta viene saltata.
pub fn local_subnets() -> Vec<IpAddrMask> {
    #[cfg(unix)]
    let result = unix::local_subnets();
    #[cfg(windows)]
    let result = windows::local_subnets();
    result.unwrap_or_else(|e| {
        log::warn!("reti locali non lette ({e}): nessuna rotta del tunnel viene saltata");
        Vec::new()
    })
}

/// AllowedIPs (non predefiniti) uguali o interni a una sottorete locale, senza doppioni.
pub fn overlapping(allowed: &[IpAddrMask], local: &[IpAddrMask]) -> Vec<IpAddrMask> {
    let mut out: Vec<IpAddrMask> = Vec::new();
    for net in allowed {
        let net = prefix::network(net.address, net.cidr);
        if prefix::is_default(&net) || out.contains(&net) {
            continue;
        }
        if let Some(lan) = local.iter().find(|lan| prefix::within(&net, lan)) {
            log::warn!("rete {net} del progetto dentro la rete locale {lan}: non passa dalla VPN");
            out.push(net);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nets(list: &[&str]) -> Vec<IpAddrMask> {
        list.iter().map(|s| s.parse().unwrap()).collect()
    }

    #[test]
    fn salta_solo_le_reti_dentro_la_lan() {
        let allowed = nets(&[
            "10.56.210.0/24",
            "192.168.1.0/24",
            "10.56.210.1/32",
            "192.168.1.7/32",
            "192.168.0.0/16",
            "0.0.0.0/0",
            "192.168.1.0/24",
        ]);
        let local = nets(&["192.168.1.0/24", "fe80::/64"]);
        assert_eq!(overlapping(&allowed, &local), nets(&["192.168.1.0/24", "192.168.1.7/32"]));
    }

    #[test]
    fn nessuna_sovrapposizione() {
        let allowed = nets(&["10.56.210.0/24", "fd00::/64"]);
        assert!(overlapping(&allowed, &nets(&["192.168.1.0/24", "fe80::/64"])).is_empty());
        assert!(overlapping(&allowed, &[]).is_empty());
    }

    #[test]
    fn rete_scritta_con_bit_d_host() {
        let allowed = nets(&["192.168.1.5/24"]);
        assert_eq!(overlapping(&allowed, &nets(&["192.168.1.0/24"])), nets(&["192.168.1.0/24"]));
    }

    #[test]
    fn legge_le_reti_locali_senza_errori() {
        for net in local_subnets() {
            assert!(!net.address.is_loopback(), "{net}");
        }
    }
}
