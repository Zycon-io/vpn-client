//! Interfaccia WireGuard del sistema tramite `defguard_wireguard_rs`:
//! Linux kernel (netlink, ripiego userspace se manca il modulo), macOS userspace
//! (boringtun su `utun`), Windows WireGuardNT.

use defguard_wireguard_rs::{
    InterfaceConfiguration, WGApi, WireguardInterfaceApi, host::Host, key::Key, net::IpAddrMask, peer::Peer,
};

use crate::conf::WgConf;

pub type Api = Box<dyn WireguardInterfaceApi + Send>;

/// Crea l'interfaccia vuota.
pub fn create(ifname: &str) -> Result<Api, String> {
    platform_create(ifname).map_err(|e| format!("creazione di {ifname}: {e}"))
}

#[cfg(target_os = "linux")]
fn platform_create(ifname: &str) -> Result<Api, String> {
    use defguard_wireguard_rs::{Kernel, Userspace};
    let mut api = WGApi::<Kernel>::new(ifname).map_err(|e| e.to_string())?;
    match api.create_interface() {
        Ok(()) => Ok(Box::new(api)),
        Err(e) if !std::path::Path::new("/sys/module/wireguard").exists() => {
            log::warn!("WireGuard del kernel non disponibile ({e}): uso userspace");
            let mut api = WGApi::<Userspace>::new(ifname).map_err(|e| e.to_string())?;
            api.create_interface().map_err(|e| e.to_string())?;
            Ok(Box::new(api))
        }
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(target_os = "macos")]
fn platform_create(ifname: &str) -> Result<Api, String> {
    let mut api = WGApi::<defguard_wireguard_rs::Userspace>::new(ifname).map_err(|e| e.to_string())?;
    api.create_interface().map_err(|e| e.to_string())?;
    Ok(Box::new(api))
}

#[cfg(windows)]
fn platform_create(ifname: &str) -> Result<Api, String> {
    crate::platform::windows_dll_present()?;
    let mut api = WGApi::<defguard_wireguard_rs::Kernel>::new(ifname).map_err(|e| e.to_string())?;
    api.create_interface().map_err(|e| e.to_string())?;
    Ok(Box::new(api))
}

/// Peer WireGuard dal `.conf` (risolve gli Endpoint con nome).
pub fn peers(conf: &WgConf) -> Result<Vec<Peer>, String> {
    conf.peers
        .iter()
        .map(|p| {
            let mut peer = Peer::new(p.public_key.clone());
            peer.preshared_key = p.preshared_key.clone();
            peer.set_allowed_ips(p.allowed_ips.clone());
            peer.persistent_keepalive_interval = p.persistent_keepalive;
            if let Some(ep) = &p.endpoint {
                peer.set_endpoint(ep).map_err(|e| format!("Endpoint {ep}: {e}"))?;
            }
            Ok(peer)
        })
        .collect()
}

/// Esito di [`configure`]: endpoint con una rotta dedicata (da togliere in [`remove`]) e reti
/// del `.conf` non instradate perché coincidono con la rete locale.
pub struct Configured {
    pub endpoint_routes: Vec<String>,
    pub skipped: Vec<IpAddrMask>,
}

/// Indirizzi, chiave, peer, rotte (gli AllowedIPs, meno quelli dentro la LAN) e DNS (vedi `dns.rs`).
/// `local` sono le sottoreti locali lette prima di creare l'interfaccia.
pub fn configure(api: &Api, ifname: &str, conf: &WgConf, private: &Key, local: &[IpAddrMask]) -> Result<Configured, String> {
    let peers = peers(conf)?;
    let config = InterfaceConfiguration {
        name: ifname.to_owned(),
        prvkey: private.to_string(),
        addresses: conf.interface.addresses.clone(),
        port: conf.interface.listen_port.unwrap_or(0),
        peers: peers.clone(),
        mtu: conf.interface.mtu,
        fwmark: None,
    };
    api.configure_interface(&config).map_err(|e| format!("configurazione: {e}"))?;
    let allowed: Vec<IpAddrMask> = peers.iter().flat_map(|p| p.allowed_ips.iter().cloned()).collect();
    let skipped = super::lan::overlapping(&allowed, local);
    let (routing, endpoint_routes) = super::routing::routing_peers(&peers, &skipped);
    api.configure_peer_routing(&routing).map_err(|e| format!("rotte: {e}"))?;
    let routed: Vec<IpAddrMask> = routing.iter().flat_map(|p| p.allowed_ips.iter().cloned()).collect();
    let plan = super::dns::plan(&conf.interface.dns_servers, &routed);
    super::dns::apply(api, ifname, &plan, &conf.interface.dns_search)?;
    Ok(Configured { endpoint_routes, skipped })
}

pub fn read(api: &Api) -> Result<Host, String> {
    api.read_interface_data().map_err(|e| e.to_string())
}

#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
pub fn remove(api: &mut Api, ifname: &str, endpoint_routes: &[String]) -> Result<(), String> {
    for endpoint in endpoint_routes {
        if let Err(e) = api.remove_endpoint_routing(endpoint) {
            log::warn!("rotta verso {endpoint}: {e}");
        }
    }
    let result = api.remove_interface().map_err(|e| e.to_string());
    #[cfg(target_os = "linux")]
    if let Err(e) = &result {
        log::warn!("rimozione con la libreria fallita ({e}): cancello il link direttamente");
        return super::linux_link::delete(ifname).map_err(|e| format!("cancellazione di {ifname}: {e}"));
    }
    result
}
