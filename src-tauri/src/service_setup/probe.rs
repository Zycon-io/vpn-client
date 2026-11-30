//! Cosa c'è su questo PC: il `zycon-vpnd` portato dall'app, gli strumenti per chiedere la
//! password d'amministratore, un'installazione fatta dall'app, il gruppo dell'utente.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use super::status::Probe;
use super::version::parse_version_line;

/// Accanto all'eseguibile dell'app: `externalBin` di Tauri (AppImage `usr/bin`, `.app`
/// `Contents/MacOS`, `.deb` `/usr/bin`; nelle build di sviluppo `target/debug`).
pub fn bundled_binary() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let name = if cfg!(windows) { "zycon-vpnd.exe" } else { "zycon-vpnd" };
    let path = exe.parent()?.join(name);
    path.is_file().then_some(path)
}

/// Versione del servizio portato dall'app (letta una volta: cambia solo con l'app).
pub fn bundled_version() -> Option<String> {
    static CACHE: OnceLock<Option<String>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let out = Command::new(bundled_binary()?).arg("--version").output().ok()?;
        out.status.success().then(|| parse_version_line(&String::from_utf8_lossy(&out.stdout)))?
    }).clone()
}

pub fn in_path(program: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths).map(|d| d.join(program)).find(|p| p.is_file())
}

fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// Nome dell'utente che usa l'app (quello da mettere nel gruppo).
pub fn current_user() -> Option<String> {
    output("id", &["-un"]).filter(|u| !u.is_empty())
}

/// Membro del gruppo secondo il database (non i gruppi di questa sessione).
fn is_member(user: &str) -> bool {
    output("id", &["-Gn", user])
        .is_some_and(|g| g.split_whitespace().any(|x| x == shared_proto::UNIX_GROUP))
}

/// File messi dall'app (non dal pacchetto): vedi gli script in `packaging/*/service-setup.sh`.
const SELF_INSTALLED: &str = if cfg!(target_os = "macos") {
    "/Library/LaunchDaemons/io.zycon.vpnd.plist"
} else {
    "/usr/local/lib/systemd/system/zycon-vpnd.service"
};

pub fn probe() -> Probe {
    if !cfg!(any(target_os = "linux", target_os = "macos")) {
        // Windows: il servizio lo installa e lo aggiorna l'installer NSIS.
        return Probe { bundled: bundled_version(), ..Probe::default() };
    }
    let elevator = if cfg!(target_os = "macos") { "osascript" } else { "pkexec" };
    Probe {
        bundled: bundled_version(),
        can_elevate: in_path(elevator).is_some(),
        self_installed: Path::new(SELF_INSTALLED).is_file(),
        member: current_user().is_some_and(|u| is_member(&u)),
        can_relaunch: cfg!(target_os = "linux") && in_path("sg").is_some(),
    }
}
