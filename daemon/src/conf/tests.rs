//! Regole di `tunnel.up` sul `.conf`.

use super::{ConfError, parse};

const SERVER_PUB: &str = "8oCPzzEKTAuxUVvxEquKyCEA6zigTMKcbB6SYPU8/3c=";

/// Come lo scrive il manager (`peer_templates.py`) per una connessione con chiave utente.
fn manager_conf(extra_interface: &str, extra_peer: &str) -> String {
    format!(
        "\n[Interface]\nAddress = 10.8.0.5/32\nPrivateKey = {{{{PRIV_KEY_PLACEHOLDER}}}}\nDNS = 8.8.8.8\n{extra_interface}\n\
         [Peer]\nPublicKey = {SERVER_PUB}\nEndpoint = vpn.example.com:51820\n\
         AllowedIPs = 10.8.0.0/24, 192.168.1.0/24\nPersistentKeepalive = 25\n{extra_peer}"
    )
}

fn rejected(text: &str) -> String {
    match parse(text) {
        Err(ConfError::Rejected(m)) => m,
        other => panic!("atteso conf_rejected, avuto {other:?}"),
    }
}

#[test]
fn accetta_il_conf_del_manager() {
    let c = parse(&manager_conf("MTU = 1380\nListenPort = 51900", "")).unwrap();
    assert_eq!(c.interface.addresses[0].to_string(), "10.8.0.5/32");
    assert_eq!(c.interface.dns_servers.len(), 1);
    assert_eq!(c.interface.mtu, Some(1380));
    assert_eq!(c.interface.listen_port, Some(51900));
    let p = &c.peers[0];
    assert_eq!(p.public_key.to_string(), SERVER_PUB);
    assert_eq!(p.endpoint.as_deref(), Some("vpn.example.com:51820"));
    assert_eq!(p.allowed_ips.len(), 2);
    assert_eq!(p.persistent_keepalive, Some(25));
}

#[test]
fn rifiuta_comandi_e_chiavi_fuori_lista() {
    for bad in ["PostUp = rm -rf /", "PreUp = x", "PostDown = x", "PreDown = x", "Table = off", "SaveConfig = true", "FwMark = 1"] {
        let m = rejected(&manager_conf(bad, ""));
        assert!(m.contains("non ammessa"), "{bad}: {m}");
    }
    assert!(rejected(&manager_conf("", "PostUp = x")).contains("non ammessa"));
    assert!(rejected(&format!("{}\n[Altro]\n", manager_conf("", ""))).contains("[altro]"));
}

#[test]
fn chiavi_senza_distinzione_di_maiuscole() {
    let m = rejected(&manager_conf("postup = id", ""));
    assert!(m.contains("postup"), "{m}");
    assert!(parse(&manager_conf("mtu = 1400", "")).is_ok());
}

#[test]
fn privata_vera_o_mancante() {
    let real = manager_conf("", "").replace("{{PRIV_KEY_PLACEHOLDER}}", "yAnz5TF+lXXJte14tji3zlMNq+hd2rYUIgJBgB3fBmk=");
    assert_eq!(parse(&real).unwrap_err(), ConfError::HasPrivateKey);
    let none = manager_conf("", "").replace("PrivateKey = {{PRIV_KEY_PLACEHOLDER}}\n", "");
    assert!(rejected(&none).contains("PrivateKey"));
}

#[test]
fn valori_non_validi() {
    assert!(rejected(&manager_conf("MTU = 80", "")).contains("MTU"));
    assert!(rejected(&manager_conf("Address = 10.0.0.1/33", "")).contains("10.0.0.1/33"));
    assert!(rejected(&manager_conf("DNS = 1.1.1.1;reboot", "")).contains("DNS"));
    assert!(rejected(&manager_conf("", "PresharedKey = corta")).contains("chiave"));
    let bad_ep = manager_conf("", "").replace("vpn.example.com:51820", "vpn.example.com");
    assert!(rejected(&bad_ep).contains("Endpoint"));
    assert!(rejected(&manager_conf("MTU = 1400\nMTU = 1300", "")).contains("ripetuta"));
    assert!(rejected("PrivateKey = x\n").contains("fuori da una sezione"));
}

#[test]
fn sezioni_obbligatorie() {
    let only_iface = "[Interface]\nAddress = 10.0.0.2/32\nPrivateKey = {{PRIV_KEY_PLACEHOLDER}}\n";
    assert!(rejected(only_iface).contains("[Peer]"));
    let twice = format!("{only_iface}{only_iface}[Peer]\nPublicKey = {SERVER_PUB}\n");
    assert!(rejected(&twice).contains("ripetuta"));
    assert!(rejected(&format!("[Peer]\nPublicKey = {SERVER_PUB}\n")).contains("[Interface]"));
}

#[test]
fn dns_vuoto_domini_ipv6_e_commenti() {
    let c = parse(&manager_conf("", "").replace("DNS = 8.8.8.8", "DNS = ")).unwrap();
    assert!(c.interface.dns_servers.is_empty() && c.interface.dns_search.is_empty());
    let c = parse(&manager_conf("DNS = 10.0.0.53, corp.example # interno", "")).unwrap();
    assert_eq!(c.interface.dns_search, vec!["corp.example".to_string()]);
    let v6 = manager_conf("", "PersistentKeepalive = off").replace("vpn.example.com:51820", "[2001:db8::1]:51820");
    assert!(rejected(&v6).contains("ripetuta"));
    let v6 = manager_conf("", "").replace("vpn.example.com:51820", "[2001:db8::1]:51820");
    assert_eq!(parse(&v6).unwrap().peers[0].endpoint.as_deref(), Some("[2001:db8::1]:51820"));
}
