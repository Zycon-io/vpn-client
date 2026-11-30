//! Valori ammessi delle singole chiavi.

use std::net::IpAddr;

use defguard_wireguard_rs::{key::Key, net::IpAddrMask};

use super::lexer::Entry;
use super::{ConfError, reject};

/// Lista separata da virgole. Valore vuoto = lista vuota (il manager scrive `DNS = `
/// quando il progetto non ha DNS).
fn list(e: &Entry) -> Result<Vec<&str>, ConfError> {
    if e.value.is_empty() {
        return Ok(Vec::new());
    }
    let items: Vec<&str> = e.value.split(',').map(str::trim).collect();
    if items.iter().any(|s| s.is_empty()) {
        return reject(e.line, format!("lista «{}» con voci vuote", e.key));
    }
    Ok(items)
}

/// Chiave WireGuard: 32 byte in base64 (44 caratteri).
pub fn key(e: &Entry) -> Result<Key, ConfError> {
    if e.value.len() != 44 {
        return reject(e.line, format!("«{}» non è una chiave WireGuard", e.key));
    }
    Key::try_from(e.value.as_str())
        .or_else(|_| reject(e.line, format!("«{}» non è una chiave WireGuard", e.key)))
}

pub fn cidr_list(e: &Entry) -> Result<Vec<IpAddrMask>, ConfError> {
    list(e)?
        .into_iter()
        .map(|s| s.parse().or_else(|_| reject(e.line, format!("indirizzo «{s}» non valido"))))
        .collect()
}

/// `DNS = 10.0.0.1, corp.example` → server e domini di ricerca.
pub fn dns_list(e: &Entry, servers: &mut Vec<IpAddr>, search: &mut Vec<String>) -> Result<(), ConfError> {
    for item in list(e)? {
        if let Ok(ip) = item.parse::<IpAddr>() {
            servers.push(ip);
        } else if is_hostname(item) {
            search.push(item.to_ascii_lowercase());
        } else {
            return reject(e.line, format!("DNS «{item}» non valido"));
        }
    }
    Ok(())
}

fn is_hostname(s: &str) -> bool {
    s.len() <= 253
        && s.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

pub fn port(e: &Entry) -> Result<u16, ConfError> {
    e.value.parse().or_else(|_| reject(e.line, "porta non valida"))
}

/// Fra il minimo IPv4 (576) e il massimo di un'interfaccia (65535).
pub fn mtu(e: &Entry) -> Result<u32, ConfError> {
    match e.value.parse::<u32>() {
        Ok(v) if (576..=65535).contains(&v) => Ok(v),
        _ => reject(e.line, "MTU fuori da 576–65535"),
    }
}

/// `PersistentKeepalive = off | 0..65535`; `off` e `0` equivalgono a disattivato.
pub fn keepalive(e: &Entry) -> Result<Option<u16>, ConfError> {
    if e.value.eq_ignore_ascii_case("off") {
        return Ok(None);
    }
    match e.value.parse::<u16>() {
        Ok(0) => Ok(None),
        Ok(v) => Ok(Some(v)),
        Err(_) => reject(e.line, "PersistentKeepalive non valido"),
    }
}

/// `host:porta`, `a.b.c.d:porta` o `[v6]:porta`; il nome si risolve all'avvio del tunnel.
pub fn endpoint(e: &Entry) -> Result<String, ConfError> {
    let v = e.value.as_str();
    let (host, port) = match v.strip_prefix('[') {
        Some(rest) => match rest.split_once("]:") {
            Some((h, p)) if h.parse::<std::net::Ipv6Addr>().is_ok() => (h, p),
            _ => return reject(e.line, "Endpoint IPv6 non valido"),
        },
        None => match v.rsplit_once(':') {
            Some((h, p)) if !h.contains(':') => (h, p),
            _ => return reject(e.line, "Endpoint senza porta"),
        },
    };
    let host_ok = host.parse::<IpAddr>().is_ok() || is_hostname(host);
    match port.parse::<u16>() {
        Ok(p) if p > 0 && host_ok => Ok(v.to_owned()),
        _ => reject(e.line, "Endpoint non valido"),
    }
}
