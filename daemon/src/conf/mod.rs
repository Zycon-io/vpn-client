//! Analisi del `.conf` WireGuard ricevuto in `tunnel.up`. Il file è **analizzato**, mai
//! eseguito: solo le chiavi della lista bianca, nessun comando (`PostUp`, …).

mod lexer;
mod sections;
mod values;
#[cfg(test)]
mod tests;

use std::net::IpAddr;

use defguard_wireguard_rs::{key::Key, net::IpAddrMask};

/// `.conf` accettato. La privata non c'è: il file aveva il segnaposto.
#[derive(Debug, Clone)]
pub struct WgConf {
    pub interface: InterfaceSection,
    pub peers: Vec<PeerSection>,
}

#[derive(Debug, Clone, Default)]
pub struct InterfaceSection {
    pub addresses: Vec<IpAddrMask>,
    pub dns_servers: Vec<IpAddr>,
    /// Voci non IP di `DNS =`: domini di ricerca, come fa `wg-quick`.
    pub dns_search: Vec<String>,
    pub mtu: Option<u32>,
    pub listen_port: Option<u16>,
}

#[derive(Debug, Clone)]
pub struct PeerSection {
    pub public_key: Key,
    pub preshared_key: Option<Key>,
    pub allowed_ips: Vec<IpAddrMask>,
    /// `host:porta` o `[v6]:porta`, risolto quando si alza il tunnel.
    pub endpoint: Option<String>,
    pub persistent_keepalive: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfError {
    /// Chiave fuori lista bianca, sezione sconosciuta o valore non valido.
    #[error("{0}")]
    Rejected(String),
    /// `PrivateKey` contiene una chiave vera invece del segnaposto.
    #[error("il .conf contiene una chiave privata")]
    HasPrivateKey,
}

pub(crate) fn reject<T>(line: usize, msg: impl std::fmt::Display) -> Result<T, ConfError> {
    Err(ConfError::Rejected(format!("riga {line}: {msg}")))
}

/// Analizza il testo del `.conf` applicando le regole di `tunnel.up`.
pub fn parse(text: &str) -> Result<WgConf, ConfError> {
    let blocks = lexer::split(text)?;
    let mut interface = None;
    let mut peers = Vec::new();
    for block in blocks {
        match block.kind {
            lexer::SectionKind::Interface => {
                if interface.is_some() {
                    return reject(block.line, "[Interface] ripetuta");
                }
                interface = Some(sections::interface(&block)?);
            }
            lexer::SectionKind::Peer => peers.push(sections::peer(&block)?),
        }
    }
    let Some(interface) = interface else {
        return Err(ConfError::Rejected("manca [Interface]".into()));
    };
    if peers.is_empty() {
        return Err(ConfError::Rejected("manca [Peer]".into()));
    }
    Ok(WgConf { interface, peers })
}
