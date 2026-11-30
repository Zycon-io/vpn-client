//! Lista bianca delle chiavi per sezione e costruzione dei valori.

use std::collections::HashSet;

use shared_proto::PRIV_KEY_PLACEHOLDER;

use super::lexer::{Block, Entry};
use super::values;
use super::{ConfError, InterfaceSection, PeerSection, reject};

/// Chiavi che possono comparire più volte (valori cumulativi, come in `wg-quick`).
const CUMULATIVE: &[&str] = &["address", "dns", "allowedips"];

fn check_repeat(seen: &mut HashSet<String>, entry: &Entry) -> Result<(), ConfError> {
    if !seen.insert(entry.key.clone()) && !CUMULATIVE.contains(&entry.key.as_str()) {
        return reject(entry.line, format!("«{}» ripetuta", entry.key));
    }
    Ok(())
}

pub fn interface(block: &Block) -> Result<InterfaceSection, ConfError> {
    let mut out = InterfaceSection::default();
    let mut seen = HashSet::new();
    let mut has_placeholder = false;
    for e in &block.entries {
        check_repeat(&mut seen, e)?;
        match e.key.as_str() {
            "privatekey" if e.value == PRIV_KEY_PLACEHOLDER => has_placeholder = true,
            "privatekey" => return Err(ConfError::HasPrivateKey),
            "address" => out.addresses.extend(values::cidr_list(e)?),
            "dns" => values::dns_list(e, &mut out.dns_servers, &mut out.dns_search)?,
            "mtu" => out.mtu = Some(values::mtu(e)?),
            "listenport" => out.listen_port = Some(values::port(e)?),
            other => return reject(e.line, format!("chiave «{other}» non ammessa in [Interface]")),
        }
    }
    if !has_placeholder {
        return reject(block.line, format!("[Interface] senza PrivateKey = {PRIV_KEY_PLACEHOLDER}"));
    }
    if out.addresses.is_empty() {
        return reject(block.line, "[Interface] senza Address");
    }
    Ok(out)
}

pub fn peer(block: &Block) -> Result<PeerSection, ConfError> {
    let mut seen = HashSet::new();
    let mut public_key = None;
    let mut preshared_key = None;
    let mut allowed_ips = Vec::new();
    let mut endpoint = None;
    let mut persistent_keepalive = None;
    for e in &block.entries {
        check_repeat(&mut seen, e)?;
        match e.key.as_str() {
            "publickey" => public_key = Some(values::key(e)?),
            "presharedkey" => preshared_key = Some(values::key(e)?),
            "allowedips" => allowed_ips.extend(values::cidr_list(e)?),
            "endpoint" => endpoint = Some(values::endpoint(e)?),
            "persistentkeepalive" => persistent_keepalive = values::keepalive(e)?,
            other => return reject(e.line, format!("chiave «{other}» non ammessa in [Peer]")),
        }
    }
    let Some(public_key) = public_key else {
        return reject(block.line, "[Peer] senza PublicKey");
    };
    Ok(PeerSection { public_key, preshared_key, allowed_ips, endpoint, persistent_keepalive })
}
