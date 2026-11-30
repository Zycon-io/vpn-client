//! Testi del vassoio in italiano e inglese (il resto delle traduzioni è nella UI).

use crate::tunnel::Phase;

pub fn text(lang: &str, key: &str) -> &'static str {
    let en = lang == "en";
    match key {
        "down" => if en { "Disconnected" } else { "Disconnesso" },
        "connecting" => if en { "Connecting…" } else { "Connessione in corso…" },
        "waiting" => if en { "Waiting for the server" } else { "In attesa del server" },
        "connected" => if en { "Connected" } else { "Connesso" },
        "disconnecting" => if en { "Disconnecting…" } else { "Disconnessione in corso…" },
        "service" => if en { "VPN service not running" } else { "Servizio VPN non attivo" },
        "connect" => if en { "Connect" } else { "Connetti" },
        "disconnect" => if en { "Disconnect" } else { "Disconnetti" },
        "open" => if en { "Open Zycon VPN" } else { "Apri Zycon VPN" },
        _ => if en { "Quit" } else { "Esci" },
    }
}

pub fn phase_key(phase: Phase) -> &'static str {
    match phase {
        Phase::Down => "down",
        Phase::Connecting => "connecting",
        Phase::Waiting => "waiting",
        Phase::Connected => "connected",
        Phase::Disconnecting => "disconnecting",
        Phase::ServiceUnavailable => "service",
    }
}
