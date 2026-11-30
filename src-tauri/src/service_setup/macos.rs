//! macOS: `osascript` con `do shell script … with administrator privileges` (Apple TN2065)
//! esegue `packaging/macos/service-setup.sh` come root. Binario e plist si leggono
//! direttamente dal bundle (`Contents/MacOS`, `Contents/Resources`), verificati con sha256.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::elevate::{self, Elevator};
use crate::error::{codes, AppError, AppResult};

pub const SCRIPT: &str = include_str!("../../packaging/macos/service-setup.sh");

/// Gli argomenti arrivano come `argv` (niente testo da sfuggire in Rust): ognuno passa per
/// `quoted form of`, «sicuro da ogni ulteriore interpretazione della shell» (TN2065).
const APPLESCRIPT: &[&str] = &[
    "on run argv",
    "set cmd to \"/bin/sh -c \" & quoted form of (item 1 of argv) & \" zycon-vpnd-setup\"",
    "repeat with i from 2 to count of argv",
    "set cmd to cmd & \" \" & quoted form of (item i of argv)",
    "end repeat",
    "do shell script cmd with administrator privileges",
    "end run",
];

/// `Contents/Resources/io.zycon.vpnd.plist` accanto a `Contents/MacOS/zycon-vpnd`.
pub fn bundled_plist(binary: &Path) -> Option<PathBuf> {
    let p = binary.parent()?.parent()?.join("Resources/io.zycon.vpnd.plist");
    p.is_file().then_some(p)
}

pub fn osascript_args(action: Vec<OsString>) -> Vec<OsString> {
    let mut args: Vec<OsString> = APPLESCRIPT.iter().flat_map(|l| ["-e".into(), (*l).into()]).collect();
    args.push(SCRIPT.into());
    args.extend(action);
    args
}

pub fn sha256_of(files: &[&Path]) -> AppResult<String> {
    let mut h = Sha256::new();
    for f in files {
        h.update(std::fs::read(f).map_err(|e| AppError::new(codes::INTERNAL).with_detail(e.to_string()))?);
    }
    Ok(format!("{:x}", h.finalize()))
}

pub async fn install(binary: &Path, user: &str) -> AppResult<()> {
    let plist = bundled_plist(binary)
        .ok_or_else(|| AppError::new(elevate::UNSUPPORTED).with_detail("io.zycon.vpnd.plist non trovato nell'app"))?;
    let sum = sha256_of(&[binary, &plist])?;
    let action = vec!["install".into(), binary.into(), plist.into(), user.into(), sum.into()];
    elevate::run(Elevator::Osascript, osascript_args(action)).await
}

pub async fn uninstall() -> AppResult<()> {
    elevate::run(Elevator::Osascript, osascript_args(vec!["uninstall".into()])).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argomenti_di_osascript() {
        let args = osascript_args(vec!["uninstall".into()]);
        assert_eq!(args.iter().filter(|a| *a == "-e").count(), APPLESCRIPT.len());
        assert_eq!(args[args.len() - 2], OsString::from(SCRIPT));
        assert_eq!(args.last().unwrap(), "uninstall");
    }

    #[test]
    fn plist_nel_bundle() {
        let dir = tempfile::tempdir().unwrap();
        let macos = dir.path().join("Zycon VPN.app/Contents/MacOS");
        std::fs::create_dir_all(&macos).unwrap();
        std::fs::create_dir_all(macos.parent().unwrap().join("Resources")).unwrap();
        let bin = macos.join("zycon-vpnd");
        assert_eq!(bundled_plist(&bin), None);
        std::fs::write(macos.parent().unwrap().join("Resources/io.zycon.vpnd.plist"), "x").unwrap();
        assert!(bundled_plist(&bin).unwrap().ends_with("Contents/Resources/io.zycon.vpnd.plist"));
    }
}
