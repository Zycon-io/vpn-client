//! `packaging/linux/service-setup.sh` in una radice finta: installa, ripete, rifiuta file
//! alterati e utenti non validi, rispetta il servizio del `.deb`, disinstalla.

use super::linux::{Staging, SCRIPT};
use super::script_tests::{fake_binary, mode, no_leftovers, Sandbox};

const STUBS: &[(&str, &str)] = &[
    ("systemctl", "exit 0"),
    ("systemd-sysusers", "exit 0"),
    ("usermod", "exit 0"),
    ("groupdel", "exit 0"),
    ("getent", "[ \"$1 $2\" = \"passwd tester\" ]"),
];

fn staged(sb: &Sandbox, content: &str) -> Staging {
    let src = sb.dir.path().join("app");
    std::fs::create_dir_all(&src).unwrap();
    Staging::create(&fake_binary(&src, content), sb.dir.path()).unwrap()
}

#[test]
fn installa_e_ripete_senza_danni() {
    let sb = Sandbox::new(STUBS);
    let st = staged(&sb, "versione 1");
    let dir = st.dir.to_str().unwrap();
    assert_eq!(sb.run(SCRIPT, &["install", dir, "tester", &st.sha256], true).0, 0);
    let bin = sb.file("usr/local/bin/zycon-vpnd");
    assert_eq!(std::fs::read_to_string(&bin).unwrap(), "versione 1");
    assert_eq!(mode(&bin), 0o755);
    let unit = std::fs::read_to_string(sb.file("usr/local/lib/systemd/system/zycon-vpnd.service")).unwrap();
    assert!(unit.contains("\nExecStart=/usr/local/bin/zycon-vpnd run\n"), "{unit}");
    assert!(!unit.contains("/usr/bin/zycon-vpnd"));
    let sysusers = sb.file("usr/local/lib/sysusers.d/zycon-vpnd.conf");
    assert!(std::fs::read_to_string(&sysusers).unwrap().contains("g zycon-vpn"));
    let calls = sb.calls();
    for want in [
        format!("systemd-sysusers {}", sysusers.display()),
        "usermod -aG zycon-vpn tester".into(),
        "systemctl daemon-reload".into(),
        "systemctl enable zycon-vpnd.service".into(),
        "systemctl restart zycon-vpnd.service".into(),
    ] {
        assert!(calls.contains(&want), "manca «{want}» in:\n{calls}");
    }
    // Aggiornamento (AppImage nuova): stesso comando, binario sostituito.
    let st2 = staged(&sb, "versione 2");
    assert_eq!(sb.run(SCRIPT, &["install", st2.dir.to_str().unwrap(), "tester", &st2.sha256], true).0, 0);
    assert_eq!(std::fs::read_to_string(&bin).unwrap(), "versione 2");
    no_leftovers(&sb.root());
}

#[test]
fn rifiuta_file_alterati_utenti_e_non_root() {
    let sb = Sandbox::new(STUBS);
    let st = staged(&sb, "originale");
    let dir = st.dir.to_str().unwrap();
    std::fs::write(st.dir.join("zycon-vpnd"), "sostituito").unwrap();
    let (code, err) = sb.run(SCRIPT, &["install", dir, "tester", &st.sha256], true);
    assert_eq!(code, 3, "{err}");
    assert!(!sb.file("usr/local/bin/zycon-vpnd").exists());
    no_leftovers(&sb.root());
    assert_eq!(sb.run(SCRIPT, &["install", dir, "root", &st.sha256], true).0, 4);
    assert_eq!(sb.run(SCRIPT, &["install", dir, "sconosciuto", &st.sha256], true).0, 4);
    assert_eq!(sb.run(SCRIPT, &["install", dir], true).0, 2);
    assert_eq!(sb.run(SCRIPT, &["boh"], true).0, 2);
    // Senza radice finta e senza root: si ferma subito.
    assert_eq!(sb.run(SCRIPT, &["uninstall"], false), (2, "zycon-vpnd-setup: serve root\n".into()));
}

#[test]
fn servizio_del_pacchetto_e_disinstallazione() {
    let sb = Sandbox::new(STUBS);
    let st = staged(&sb, "x");
    let dir = st.dir.to_str().unwrap();
    assert_eq!(sb.run(SCRIPT, &["install", dir, "tester", &st.sha256], true).0, 0);
    let pkg = sb.file("usr/lib/systemd/system/zycon-vpnd.service");
    std::fs::create_dir_all(pkg.parent().unwrap()).unwrap();
    std::fs::write(&pkg, "[Unit]\n").unwrap();
    // Col .deb presente: via i file nostri (coprirebbero i suoi), gruppo e avvio sì.
    assert_eq!(sb.run(SCRIPT, &["install", dir, "tester", &st.sha256], true).0, 0);
    assert!(!sb.file("usr/local/bin/zycon-vpnd").exists());
    assert!(sb.calls().contains(&format!("systemd-sysusers {}", sb.file("usr/lib/sysusers.d/zycon-vpnd.conf").display())));
    assert_eq!(sb.run(SCRIPT, &["uninstall"], true).0, 5);
    std::fs::remove_file(&pkg).unwrap();

    assert_eq!(sb.run(SCRIPT, &["install", dir, "tester", &st.sha256], true).0, 0);
    std::fs::create_dir_all(sb.file("var/lib/zycon-vpnd/keys")).unwrap();
    assert_eq!(sb.run(SCRIPT, &["uninstall"], true).0, 0);
    for f in ["usr/local/bin/zycon-vpnd", "usr/local/lib/systemd/system/zycon-vpnd.service", "usr/local/lib/sysusers.d/zycon-vpnd.conf"] {
        assert!(!sb.file(f).exists(), "{f} rimasto");
    }
    assert!(sb.file("var/lib/zycon-vpnd/keys").exists(), "le chiavi restano senza --purge");
    assert!(sb.calls().contains("systemctl disable --now zycon-vpnd.service"));
    assert_eq!(sb.run(SCRIPT, &["uninstall", "--purge"], true).0, 0);
    assert!(!sb.file("var/lib/zycon-vpnd").exists());
    assert!(sb.calls().contains("groupdel zycon-vpn"));
}
