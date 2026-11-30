//! Questo dispositivo: una chiave per PC custodita dal servizio, registrata
//! come `UserKey` col nome del PC; riconoscimento delle connessioni proprie.

mod devices;
mod registry;

pub use registry::{DeviceManager, DeviceStatus, DeviceView};

use serde::Serialize;

use crate::api::server_url::host_part;
use crate::api::types::VpnConnection;

/// `"<server-host>#<user-id>"` (protocollo app ⇄ servizio).
pub fn account_id(origin: &str, user_id: u64) -> String {
    format!("{}#{user_id}", host_part(origin))
}

/// Nome proposto per il PC: il nome host del sistema.
pub fn default_device_name() -> String {
    let name = gethostname::gethostname().to_string_lossy().trim().to_owned();
    if name.is_empty() { "PC".to_owned() } else { name }
}

/// Di chi è una connessione rispetto a questo PC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Ownership {
    /// Usa la chiave di questo PC: si può connettere.
    ThisDevice,
    /// Usa un'altra chiave dell'utente: la privata non è qui.
    OtherDevice,
    /// Il server non dice la chiave (backend non aggiornato).
    Unknown,
    /// Non è dell'utente (gateway, ospiti, client di altri).
    NotMine,
}

pub fn ownership(conn: &VpnConnection, local_public_key: Option<&str>) -> Ownership {
    match (&conn.client_public_key, local_public_key) {
        (None, _) if conn.has_config => Ownership::Unknown,
        (None, _) | (Some(None), _) => Ownership::NotMine,
        (Some(Some(_)), None) => Ownership::OtherDevice,
        (Some(Some(k)), Some(local)) if k.trim() == local.trim() => Ownership::ThisDevice,
        (Some(Some(_)), Some(_)) => Ownership::OtherDevice,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn(key: Option<Option<&str>>, has_config: bool) -> VpnConnection {
        VpnConnection {
            id: 1, uuid: "u".into(), identifier: "c".into(), registration_number: None,
            vpn_client_ip_address: None, connection_type: Some("client".into()),
            connection_enabled: true, has_config, is_host: false, is_guest: false,
            client_public_key: key.map(|k| k.map(str::to_owned)), user_key_id: None,
        }
    }

    #[test]
    fn riconosce_questo_e_altro_dispositivo() {
        assert_eq!(ownership(&conn(Some(Some("PK")), true), Some("PK")), Ownership::ThisDevice);
        assert_eq!(ownership(&conn(Some(Some("ALTRA")), true), Some("PK")), Ownership::OtherDevice);
        assert_eq!(ownership(&conn(Some(Some("PK")), true), None), Ownership::OtherDevice);
    }

    #[test]
    fn campo_assente_o_nullo() {
        assert_eq!(ownership(&conn(None, true), Some("PK")), Ownership::Unknown);
        assert_eq!(ownership(&conn(None, false), Some("PK")), Ownership::NotMine);
        assert_eq!(ownership(&conn(Some(None), false), Some("PK")), Ownership::NotMine);
    }

    #[test]
    fn account_con_porta() {
        assert_eq!(account_id("http://localhost:18000", 1), "localhost:18000#1");
        assert_eq!(account_id("https://console.zycon.io", 42), "console.zycon.io#42");
    }
}
