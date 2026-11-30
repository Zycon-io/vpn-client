//! Attrezzi per il test del tunnel: namespace di rete del «server», comandi, servizio.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Esegue un comando e ne restituisce lo stdout; in caso d'errore il test si ferma.
pub fn run(cmd: &str, args: &[&str]) -> String {
    let out = Command::new(cmd)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("{cmd} non eseguibile ({e}): servono iproute2, wireguard-tools, util-linux"));
    assert!(
        out.status.success(),
        "{cmd} {args:?} fallito: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

pub fn succeeds(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd).args(args).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

pub fn wait_until(what: &str, timeout: Duration, mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    while !check() {
        assert!(start.elapsed() < timeout, "scaduto il tempo: {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Un secondo namespace di rete (stesso user namespace), tenuto vivo da `sleep`.
pub struct ServerNs {
    keeper: Child,
    pid: String,
}

impl ServerNs {
    pub fn spawn() -> Self {
        let keeper = Command::new("unshare").args(["--net", "--", "sleep", "600"]).spawn().expect("unshare --net");
        let pid = keeper.id().to_string();
        let own = std::fs::read_link("/proc/self/ns/net").unwrap();
        let theirs = format!("/proc/{pid}/ns/net");
        wait_until("namespace del server", Duration::from_secs(5), || {
            std::fs::read_link(&theirs).is_ok_and(|ns| ns != own)
        });
        Self { keeper, pid }
    }

    pub fn pid(&self) -> &str {
        &self.pid
    }

    /// Esegue `cmd` dentro il namespace del server.
    pub fn run(&self, cmd: &str, args: &[&str]) -> String {
        let mut full = vec!["--target", self.pid.as_str(), "--net", "--", cmd];
        full.extend_from_slice(args);
        run("nsenter", &full)
    }
}

impl Drop for ServerNs {
    fn drop(&mut self) {
        let _ = self.keeper.kill();
        let _ = self.keeper.wait();
    }
}

/// `zycon-vpnd` avviato con socket e stato in una cartella temporanea.
pub struct DaemonProc {
    child: Child,
    pub socket: PathBuf,
}

impl DaemonProc {
    pub fn start(dir: &Path, group: &str) -> Self {
        let socket = dir.join("vpnd.sock");
        let state = dir.join("state");
        let child = Command::new(env!("CARGO_BIN_EXE_zycon-vpnd"))
            .args(["run", "--endpoint", socket.to_str().unwrap(), "--group", group])
            .args(["--state-dir", state.to_str().unwrap()])
            .env("RUST_LOG", "debug")
            .spawn()
            .expect("avvio di zycon-vpnd");
        wait_until("socket del servizio", Duration::from_secs(10), || socket.exists());
        Self { child, socket }
    }

    /// SIGTERM e attesa dell'uscita pulita.
    pub fn stop(mut self) -> bool {
        run("kill", &["-TERM", &self.child.id().to_string()]);
        self.child.wait().is_ok_and(|s| s.success())
    }
}

impl Drop for DaemonProc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
