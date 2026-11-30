//! Linux (AppImage o servizio fermo): `pkexec` esegue `packaging/linux/service-setup.sh`
//! passato come testo, coi file preparati in una cartella temporanea dell'utente.
//! Il FUSE dell'AppImage non è leggibile da root (mount.fuse3(8), `allow_other`): si copia.

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::elevate::{self, Elevator};
use crate::error::{codes, AppError, AppResult};

pub const SCRIPT: &str = include_str!("../../packaging/linux/service-setup.sh");
pub const UNIT: &str = include_str!("../../../daemon/packaging/linux/zycon-vpnd.service");
pub const SYSUSERS: &str = include_str!("../../../daemon/packaging/linux/zycon-vpnd.sysusers");

fn io_err(e: std::io::Error) -> AppError {
    AppError::new(codes::INTERNAL).with_detail(e.to_string())
}

/// Cartella 0700 con binario, unit e sysusers; si cancella da sola.
pub struct Staging {
    pub dir: PathBuf,
    /// sha256 di binario + unit + sysusers, verificato dallo script dopo la copia.
    pub sha256: String,
}

impl Staging {
    pub fn create(binary: &Path, parent: &Path) -> AppResult<Self> {
        let dir = parent.join(format!("zycon-vpnd-setup-{:016x}", rand::random::<u64>()));
        fs::DirBuilder::new().mode(0o700).create(&dir).map_err(io_err)?;
        let mut staging = Self { dir, sha256: String::new() };
        let bin = fs::read(binary).map_err(io_err)?;
        fs::write(staging.dir.join("zycon-vpnd"), &bin).map_err(io_err)?;
        fs::write(staging.dir.join("zycon-vpnd.service"), UNIT).map_err(io_err)?;
        fs::write(staging.dir.join("zycon-vpnd.sysusers"), SYSUSERS).map_err(io_err)?;
        let mut h = Sha256::new();
        h.update(&bin);
        h.update(UNIT);
        h.update(SYSUSERS);
        staging.sha256 = format!("{:x}", h.finalize());
        Ok(staging)
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Argomenti di `sh -c <script> zycon-vpnd-setup <azione…>` (anche per pkexec).
pub fn script_args(action: Vec<OsString>) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["-c".into(), SCRIPT.into(), "zycon-vpnd-setup".into()];
    args.extend(action);
    args
}

fn pkexec_args(action: Vec<OsString>) -> Vec<OsString> {
    let mut args = vec![OsString::from("/bin/sh")];
    args.extend(script_args(action));
    args
}

pub async fn install(binary: &Path, user: &str) -> AppResult<()> {
    let staging = Staging::create(binary, &std::env::temp_dir())?;
    let action = vec!["install".into(), staging.dir.clone().into(), user.into(), staging.sha256.clone().into()];
    elevate::run(Elevator::Pkexec, pkexec_args(action)).await
}

pub async fn uninstall() -> AppResult<()> {
    elevate::run(Elevator::Pkexec, pkexec_args(vec!["uninstall".into()])).await
}

/// Riapre l'app nel gruppo `zycon-vpn` con `sg` (newgrp(1): ambiente conservato, nessuna
/// password per i membri) appena questa istanza è uscita.
pub fn relaunch() -> AppResult<()> {
    let group = shared_proto::UNIX_GROUP;
    let check = std::process::Command::new("sg").args([group, "-c", "true"]).output().map_err(io_err)?;
    if !check.status.success() {
        return Err(AppError::new(elevate::FAILED).with_detail(String::from_utf8_lossy(&check.stderr).into_owned()));
    }
    // Nell'AppImage l'eseguibile è nel FUSE temporaneo: si riapre il file .AppImage.
    let target = std::env::var_os("APPIMAGE").map(PathBuf::from)
        .map_or_else(std::env::current_exe, Ok).map_err(io_err)?;
    std::process::Command::new("sg")
        .args([group, "-c", r#"while kill -0 "$ZYCON_OLD_PID" 2>/dev/null; do sleep 0.2; done; exec "$ZYCON_RELAUNCH""#])
        .env("ZYCON_OLD_PID", std::process::id().to_string())
        .env("ZYCON_RELAUNCH", target)
        .spawn()
        .map_err(io_err)?;
    Ok(())
}
