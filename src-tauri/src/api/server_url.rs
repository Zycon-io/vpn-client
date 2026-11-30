//! URL del server: solo l'origine (`schema://host[:porta]`). `https` sempre,
//! `http` solo verso questo computer (ambiente di prova locale).

use url::{Host, Url};

use crate::error::{codes, AppError, AppResult};

pub const DEFAULT_SERVER: &str = "https://console.zycon.io";

pub fn normalize(input: &str) -> AppResult<String> {
    let trimmed = input.trim().trim_end_matches('/');
    let invalid = |why: &str| AppError::new(codes::INVALID_SERVER_URL).with_detail(why.to_owned());
    let url = Url::parse(trimmed).map_err(|e| invalid(&e.to_string()))?;
    let host = url.host().ok_or_else(|| invalid("host mancante"))?;
    match url.scheme() {
        "https" => {}
        "http" if is_loopback(&host) => {}
        "http" => return Err(invalid("http è ammesso solo per localhost")),
        _ => return Err(invalid("schema non supportato")),
    }
    if url.path() != "/" || url.query().is_some() || url.fragment().is_some() {
        return Err(invalid("indica solo l'indirizzo del server, senza percorso"));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(invalid("credenziali nell'indirizzo non ammesse"));
    }
    Ok(url.origin().ascii_serialization())
}

fn is_loopback(host: &Host<&str>) -> bool {
    match host {
        Host::Domain(d) => d.eq_ignore_ascii_case("localhost"),
        Host::Ipv4(ip) => ip.is_loopback(),
        Host::Ipv6(ip) => ip.is_loopback(),
    }
}

/// `host[:porta]` dell'origine: la prima metà dell'`account` del servizio.
pub fn host_part(origin: &str) -> String {
    Url::parse(origin)
        .ok()
        .and_then(|u| {
            let host = u.host_str()?.to_owned();
            Some(match u.port() {
                Some(p) => format!("{host}:{p}"),
                None => host,
            })
        })
        .unwrap_or_else(|| origin.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accetta_https_e_toglie_la_barra() {
        assert_eq!(normalize(" https://console.zycon.io/ ").unwrap(), DEFAULT_SERVER);
        assert_eq!(normalize("https://vpn.example.com:8443").unwrap(), "https://vpn.example.com:8443");
    }

    #[test]
    fn http_solo_in_locale() {
        assert_eq!(normalize("http://localhost:18000").unwrap(), "http://localhost:18000");
        assert_eq!(normalize("http://127.0.0.1:18080").unwrap(), "http://127.0.0.1:18080");
        assert!(normalize("http://console.zycon.io").is_err());
    }

    #[test]
    fn rifiuta_percorsi_e_schemi_strani() {
        assert!(normalize("https://console.zycon.io/api/").is_err());
        assert!(normalize("ftp://console.zycon.io").is_err());
        assert!(normalize("https://u:p@console.zycon.io").is_err());
        assert!(normalize("console.zycon.io").is_err());
    }

    #[test]
    fn host_con_porta() {
        assert_eq!(host_part("https://console.zycon.io"), "console.zycon.io");
        assert_eq!(host_part("http://localhost:18000"), "localhost:18000");
    }
}
