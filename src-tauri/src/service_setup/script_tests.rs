//! Gli script d'installazione veri, eseguiti in una radice finta (`ZYCON_SETUP_ROOT`) con
//! systemctl, sysusers, usermod, launchctl… sostituiti da finti che annotano le chiamate.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Sandbox {
    pub dir: tempfile::TempDir,
}

/// Finto che annota «nome argomenti» in calls.log; `body` decide l'uscita.
const STUB: &str = "#!/bin/sh\necho \"$(basename \"$0\") $*\" >> \"$ZYCON_SETUP_ROOT/calls.log\"\n";

impl Sandbox {
    pub fn new(stubs: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("root")).unwrap();
        std::fs::create_dir_all(dir.path().join("stubs")).unwrap();
        let sb = Self { dir };
        for (name, body) in stubs {
            let p = sb.dir.path().join("stubs").join(name);
            std::fs::write(&p, format!("{STUB}{body}\n")).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        sb
    }

    pub fn root(&self) -> PathBuf {
        self.dir.path().join("root")
    }

    pub fn file(&self, rel: &str) -> PathBuf {
        self.root().join(rel)
    }

    pub fn calls(&self) -> String {
        std::fs::read_to_string(self.file("calls.log")).unwrap_or_default()
    }

    /// `sh -c <script> zycon-vpnd-setup <args>` come lo lancia l'app → (uscita, stderr).
    pub fn run(&self, script: &str, args: &[&str], with_root: bool) -> (i32, String) {
        let path = format!("{}:{}", self.dir.path().join("stubs").display(), std::env::var("PATH").unwrap());
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", script, "zycon-vpnd-setup"]).args(args).env("PATH", path);
        if with_root {
            cmd.env("ZYCON_SETUP_ROOT", self.root());
        } else {
            cmd.env_remove("ZYCON_SETUP_ROOT");
        }
        let out = cmd.output().unwrap();
        (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

pub fn mode(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

/// Un «binario» qualunque: lo script lo copia e lo verifica, non lo esegue.
pub fn fake_binary(dir: &Path, content: &str) -> PathBuf {
    let p = dir.join("zycon-vpnd");
    std::fs::write(&p, content).unwrap();
    p
}

/// Nessun file temporaneo dello script rimasto nella radice.
pub fn no_leftovers(root: &Path) {
    let lib = root.join("usr/local/lib");
    if let Ok(entries) = std::fs::read_dir(lib) {
        for e in entries {
            let name = e.unwrap().file_name().to_string_lossy().into_owned();
            assert!(!name.starts_with(".zycon-vpnd-setup"), "rimasto {name}");
        }
    }
}
