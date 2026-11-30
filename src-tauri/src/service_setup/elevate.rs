//! Esecuzione con privilegi d'amministratore (pkexec / osascript) e traduzione dell'esito
//! in codici d'errore per la UI.

use std::ffi::OsString;
use std::process::Command;

use crate::error::{codes, AppError, AppResult};

pub const CANCELLED: &str = "service_install_cancelled";
pub const DENIED: &str = "service_install_denied";
pub const FAILED: &str = "service_install_failed";
pub const MANAGED: &str = "service_managed_by_package";
pub const UNSUPPORTED: &str = "service_install_unsupported";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum Elevator {
    /// polkit: 126 finestra chiusa, 127 non autorizzato (pkexec(1)).
    Pkexec,
    /// AppleScript: annullare dà l'errore -128 «User canceled».
    Osascript,
}

/// Esito → errore. `code` è quello del processo; `stderr` contiene il messaggio dello script.
pub fn map_exit(elevator: Elevator, code: Option<i32>, stderr: &str) -> AppError {
    let tail: String = stderr.trim().lines().rev().take(4).collect::<Vec<_>>().into_iter().rev()
        .collect::<Vec<_>>().join("\n");
    let detail = format!("uscita {}: {tail}", code.map(|c| c.to_string()).unwrap_or_else(|| "segnale".into()));
    let err = match (elevator, code) {
        (Elevator::Pkexec, Some(126)) => AppError::new(CANCELLED),
        (Elevator::Pkexec, Some(127)) => AppError::new(DENIED),
        (Elevator::Osascript, _) if stderr.contains("(-128)") => AppError::new(CANCELLED),
        // Uscita 5 dello script Linux: servizio del `.deb`.
        (Elevator::Pkexec, Some(5)) => AppError::new(MANAGED),
        _ => AppError::new(FAILED),
    };
    err.with_detail(detail)
}

/// Esegue e aspetta (in un thread bloccante: la finestra della password può restare aperta).
#[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
pub async fn run(elevator: Elevator, args: Vec<OsString>) -> AppResult<()> {
    let program = match elevator {
        Elevator::Pkexec => "pkexec",
        Elevator::Osascript => "osascript",
    };
    let out = tokio::task::spawn_blocking(move || {
        Command::new(program).args(args).env_remove("ZYCON_SETUP_ROOT").output()
    })
    .await
    .map_err(|e| AppError::new(codes::INTERNAL).with_detail(e.to_string()))?
    .map_err(|e| AppError::new(UNSUPPORTED).with_detail(format!("{program}: {e}")))?;
    if out.status.success() {
        return Ok(());
    }
    Err(map_exit(elevator, out.status.code(), &String::from_utf8_lossy(&out.stderr)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esiti_di_pkexec() {
        assert_eq!(map_exit(Elevator::Pkexec, Some(126), "").code, CANCELLED);
        assert_eq!(map_exit(Elevator::Pkexec, Some(127), "Not authorized").code, DENIED);
        assert_eq!(map_exit(Elevator::Pkexec, Some(5), "").code, MANAGED);
        let e = map_exit(Elevator::Pkexec, Some(3), "riga\nzycon-vpnd-setup: file alterati (sha256 x)\n");
        assert_eq!(e.code, FAILED);
        assert!(e.detail.unwrap().contains("uscita 3: riga\nzycon-vpnd-setup: file alterati"));
        assert!(map_exit(Elevator::Pkexec, None, "").detail.unwrap().contains("segnale"));
    }

    #[test]
    fn esiti_di_osascript() {
        let cancel = "0:200: execution error: User canceled. (-128)";
        assert_eq!(map_exit(Elevator::Osascript, Some(1), cancel).code, CANCELLED);
        let failed = "execution error: zycon-vpnd-setup: avvio non riuscito (6)";
        assert_eq!(map_exit(Elevator::Osascript, Some(1), failed).code, FAILED);
    }
}
