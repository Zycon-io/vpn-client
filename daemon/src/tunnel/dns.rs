//! DNS del `.conf` sul tunnel, solo se serve e solo se funziona.
//!
//! `configure_dns` della libreria (come `wg-quick`) rende i server del `.conf` la via per *tutti* i
//! nomi quando non ci sono domini di ricerca (su systemd-resolved `~.` e `default-route yes`). Su un
//! tunnel parziale con `DNS = 8.8.8.8` e AllowedIPs privati le query finiscono in un tunnel che
//! non porta a 8.8.8.8: nessun nome si risolve più. Qui si usano solo i server raggiungibili nel
//! tunnel (dentro un AllowedIPs instradato) e si prende la via predefinita del DNS solo se il
//! tunnel porta anche la rotta predefinita (`0.0.0.0/0` o `::/0`).
//!
//! Cosa ne fa ogni sistema (`defguard_wireguard_rs::dns`):
//! - Linux con systemd-resolved: server sul link; `~.` + `default-route yes` solo per il tunnel
//!   completo, altrimenti solo i domini di ricerca e `default-route no` (DNS diviso vero).
//!   Con `resolvconf` senza resolver locale il DNS diviso non esiste: i server raggiungibili vanno
//!   in testa a `/etc/resolv.conf` (rispondono a tutto, ma rispondono).
//! - Windows: tunnel completo = server sull'adattatore; parziale = regole NRPT solo per i domini.
//! - macOS: `networksetup` ha solo resolver globali, quindi i server raggiungibili rispondono a
//!   tutto finché il tunnel è su: per questo i server fuori dal tunnel non si applicano mai.

use std::net::IpAddr;

use defguard_wireguard_rs::{dns::DnsConfig, net::IpAddrMask};

use super::backend::Api;
use super::prefix;

#[derive(Debug, PartialEq, Eq)]
pub enum DnsPlan {
    /// Il `.conf` non ha DNS.
    Absent,
    /// DNS di sistema invariato, con il motivo (per il log).
    Untouched(String),
    Apply { servers: Vec<IpAddr>, default_route: bool },
}

/// `routed`: AllowedIPs che passano davvero nel tunnel (senza quelli saltati).
pub fn plan(servers: &[IpAddr], routed: &[IpAddrMask]) -> DnsPlan {
    if servers.is_empty() {
        return DnsPlan::Absent;
    }
    let reachable: Vec<IpAddr> =
        servers.iter().copied().filter(|s| routed.iter().any(|n| prefix::contains(n, *s))).collect();
    if reachable.is_empty() {
        let routed: Vec<String> = routed.iter().map(ToString::to_string).collect();
        return DnsPlan::Untouched(format!(
            "i DNS del .conf {servers:?} non passano dal tunnel (AllowedIPs instradati: {routed:?})"
        ));
    }
    let default_route = routed.iter().any(prefix::is_default);
    DnsPlan::Apply { servers: reachable, default_route }
}

pub fn apply(api: &Api, ifname: &str, plan: &DnsPlan, search: &[String]) -> Result<(), String> {
    let (servers, default_route) = match plan {
        DnsPlan::Absent => return Ok(()),
        DnsPlan::Untouched(reason) => {
            log::warn!("DNS di {ifname} non configurato: {reason}; resta quello del sistema");
            return Ok(());
        }
        DnsPlan::Apply { servers, default_route } => (servers, *default_route),
    };
    let search: Vec<&str> = search.iter().map(String::as_str).collect();
    let config = DnsConfig { servers, search_domains: &search, routing_domains: &[], default_route };
    if default_route {
        log::info!("DNS di {ifname}: {servers:?} per tutti i nomi (tunnel completo)");
    } else {
        log::info!("DNS di {ifname}: {servers:?} solo per i domini {search:?} (tunnel parziale)");
    }
    api.set_dns(&config).map_err(|e| format!("DNS: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nets(list: &[&str]) -> Vec<IpAddrMask> {
        list.iter().map(|s| s.parse().unwrap()).collect()
    }

    fn ips(list: &[&str]) -> Vec<IpAddr> {
        list.iter().map(|s| s.parse().unwrap()).collect()
    }

    #[test]
    fn dns_pubblici_su_tunnel_parziale_non_si_toccano() {
        let routed = nets(&["10.56.210.0/24", "192.168.1.0/24", "10.56.210.1/32"]);
        let plan = plan(&ips(&["8.8.8.8", "8.8.4.4"]), &routed);
        assert!(matches!(plan, DnsPlan::Untouched(r) if r.contains("8.8.8.8")));
    }

    #[test]
    fn solo_i_server_dentro_il_tunnel_senza_via_predefinita() {
        let routed = nets(&["10.56.210.0/24"]);
        let plan = plan(&ips(&["8.8.8.8", "10.56.210.1"]), &routed);
        assert_eq!(plan, DnsPlan::Apply { servers: ips(&["10.56.210.1"]), default_route: false });
    }

    #[test]
    fn tunnel_completo_prende_tutti_i_nomi() {
        let plan = plan(&ips(&["8.8.8.8", "2001:4860:4860::8888"]), &nets(&["0.0.0.0/0"]));
        assert_eq!(plan, DnsPlan::Apply { servers: ips(&["8.8.8.8"]), default_route: true });
        let plan = super::plan(&ips(&["10.0.0.53"]), &nets(&["10.0.0.0/8", "::/0"]));
        assert_eq!(plan, DnsPlan::Apply { servers: ips(&["10.0.0.53"]), default_route: true });
    }

    #[test]
    fn senza_dns_o_con_rete_saltata() {
        assert_eq!(plan(&[], &nets(&["0.0.0.0/0"])), DnsPlan::Absent);
        // 192.168.1.0/24 tolta perché coincide con la LAN: il suo DNS non passa dal tunnel.
        let plan = plan(&ips(&["192.168.1.1"]), &nets(&["10.56.210.0/24"]));
        assert!(matches!(plan, DnsPlan::Untouched(_)));
    }
}
