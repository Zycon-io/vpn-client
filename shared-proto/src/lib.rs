//! Protocollo locale fra l'app Zycon VPN e il servizio `zycon-vpnd`.
//!
//! Il contratto: una riga JSON per richiesta e per risposta
//! (UTF-8, terminata da `\n`, al massimo [`MAX_FRAME`] byte).
//!
//! - [`envelope`]: buste di richiesta e risposta, errori.
//! - [`methods`]: nomi dei metodi, parametri e risultati tipizzati.
//! - [`state`]: stato del tunnel.
//! - [`framing`]: lettura e scrittura di una riga limitata.
//! - [`client`]: client sincrono del trasporto (socket Unix / named pipe).

pub mod client;
pub mod envelope;
pub mod framing;
pub mod methods;
pub mod state;

pub use client::{Client, ClientError};
pub use envelope::{ErrorBody, ErrorCode, Request, Response};
pub use methods::*;
pub use state::{TunnelState, TunnelStatus};

/// Versione del protocollo parlata da questo crate (`daemon.hello`).
pub const PROTOCOL_VERSION: u32 = 1;

/// Dimensione massima di una riga, `\n` compreso (64 KiB).
pub const MAX_FRAME: usize = 64 * 1024;

/// Segnaposto che il manager scrive nel `.conf` al posto della chiave privata.
pub const PRIV_KEY_PLACEHOLDER: &str = "{{PRIV_KEY_PLACEHOLDER}}";

/// Soglia oltre la quale un handshake non conta più come «connesso» (come nel cloud).
pub const HANDSHAKE_FRESH_SECS: u64 = 180;

/// Indirizzo predefinito del servizio sul sistema corrente.
#[cfg(target_os = "linux")]
pub const DEFAULT_ENDPOINT: &str = "/run/zycon-vpnd.sock";
/// Indirizzo predefinito del servizio sul sistema corrente.
#[cfg(target_os = "macos")]
pub const DEFAULT_ENDPOINT: &str = "/var/run/zycon-vpnd.sock";
/// Indirizzo predefinito del servizio sul sistema corrente.
#[cfg(windows)]
pub const DEFAULT_ENDPOINT: &str = r"\\.\pipe\zycon-vpnd";
/// Indirizzo predefinito del servizio sul sistema corrente.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub const DEFAULT_ENDPOINT: &str = "/var/run/zycon-vpnd.sock";

/// Gruppo Unix i cui membri possono parlare col servizio.
pub const UNIX_GROUP: &str = "zycon-vpn";
