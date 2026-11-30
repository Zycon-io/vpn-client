//! Differenze fra sistemi operativi: nomi, percorsi predefiniti, prerequisiti.

use std::path::PathBuf;

/// Valore di `platform` in `daemon.hello`.
pub fn name() -> &'static str {
    if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(windows) {
        "windows"
    } else {
        "unknown"
    }
}

/// Massimo `connection_id` che sta in un nome d'interfaccia Linux (15 caratteri).
pub const MAX_CONNECTION_ID: u64 = 9_999_999_999;

/// Interfaccia per la connessione: `zycon<id>` (Linux, Windows); `utunN` libero (macOS,
/// dove il kernel accetta solo quel formato).
pub fn interface_name(connection_id: u64) -> Result<String, String> {
    if connection_id > MAX_CONNECTION_ID {
        return Err(format!("connection_id oltre {MAX_CONNECTION_ID}"));
    }
    if cfg!(target_os = "macos") {
        return free_utun();
    }
    Ok(format!("zycon{connection_id}"))
}

#[cfg(target_os = "macos")]
fn free_utun() -> Result<String, String> {
    (10..256)
        .map(|n| format!("utun{n}"))
        .find(|name| nix::net::if_::if_nametoindex(name.as_str()).is_err())
        .ok_or_else(|| "nessuna interfaccia utun libera".to_owned())
}

#[cfg(not(target_os = "macos"))]
fn free_utun() -> Result<String, String> {
    Err("utun esiste solo su macOS".into())
}

/// Cartella di stato predefinita (chiavi).
pub fn default_state_dir() -> PathBuf {
    if cfg!(target_os = "macos") {
        PathBuf::from("/Library/Application Support/zycon-vpnd")
    } else if cfg!(windows) {
        let base = std::env::var_os("ProgramData").unwrap_or_else(|| r"C:\ProgramData".into());
        PathBuf::from(base).join("zycon-vpnd")
    } else {
        PathBuf::from("/var/lib/zycon-vpnd")
    }
}

/// `defguard_wireguard_rs` carica la DLL con un percorso relativo alla cartella di lavoro:
/// il servizio si sposta nella cartella dell'eseguibile all'avvio.
#[cfg(all(windows, target_arch = "x86_64"))]
pub const WIREGUARD_DLL: &str = r"resources-windows\binaries\wireguard-amd64.dll";
#[cfg(all(windows, target_arch = "aarch64"))]
pub const WIREGUARD_DLL: &str = r"resources-windows\binaries\wireguard-arm64.dll";

#[cfg(windows)]
pub fn enter_exe_dir() -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    match exe.parent() {
        Some(dir) => std::env::set_current_dir(dir),
        None => Ok(()),
    }
}

/// Senza la DLL `defguard_wireguard_rs` andrebbe in panico: lo si controlla prima.
#[cfg(windows)]
pub fn windows_dll_present() -> Result<(), String> {
    if std::path::Path::new(WIREGUARD_DLL).is_file() {
        Ok(())
    } else {
        Err(format!("manca {WIREGUARD_DLL} accanto a zycon-vpnd.exe"))
    }
}
