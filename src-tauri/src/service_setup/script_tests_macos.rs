//! `packaging/macos/service-setup.sh` in una radice finta (gira anche su Linux: launchctl,
//! dseditgroup, xattr e id sono finti; shasum usa sha256sum dove c'è).

use super::macos::{sha256_of, SCRIPT};
use super::script_tests::{fake_binary, mode, Sandbox};

const PLIST: &str = include_str!("../../../daemon/packaging/macos/io.zycon.vpnd.plist");

const STUBS: &[(&str, &str)] = &[
    // «print» fallisce: il servizio risulta scaricato (nessuna attesa).
    ("launchctl", "[ \"$1\" != print ]"),
    // Il gruppo non c'è finché non lo si crea.
    ("dseditgroup", "[ \"$2\" != read ] || [ -f \"$ZYCON_SETUP_ROOT/group\" ]; r=$?; [ \"$2\" = create ] && touch \"$ZYCON_SETUP_ROOT/group\"; exit $r"),
    ("xattr", "exit 0"),
    ("id", "[ \"$2\" = tester ]"),
    ("shasum", "if command -v sha256sum >/dev/null; then shift 2; exec sha256sum \"$@\"; fi; exec /usr/bin/shasum \"$@\""),
];

#[test]
fn installa_aggiorna_e_disinstalla_il_launchdaemon() {
    let sb = Sandbox::new(STUBS);
    let app = sb.dir.path().join("app");
    std::fs::create_dir_all(&app).unwrap();
    let plist = app.join("io.zycon.vpnd.plist");
    std::fs::write(&plist, PLIST).unwrap();
    let bin = fake_binary(&app, "versione 1");
    let (b, p) = (bin.to_str().unwrap(), plist.to_str().unwrap());
    let sum = sha256_of(&[&bin, &plist]).unwrap();
    let (code, err) = sb.run(SCRIPT, &["install", b, p, "tester", &sum], true);
    assert_eq!(code, 0, "{err}");
    let installed = sb.file("Library/PrivilegedHelperTools/zycon-vpnd");
    let daemon = sb.file("Library/LaunchDaemons/io.zycon.vpnd.plist");
    assert_eq!((mode(&installed), mode(&daemon)), (0o755, 0o644));
    assert_eq!(std::fs::read_to_string(&daemon).unwrap(), PLIST);
    let calls = sb.calls();
    for want in [
        "dseditgroup -o create -r Zycon VPN zycon-vpn",
        "dseditgroup -o edit -a tester -t user zycon-vpn",
        "launchctl bootout system/io.zycon.vpnd",
        "launchctl enable system/io.zycon.vpnd",
        &format!("launchctl bootstrap system {}", daemon.display()),
    ] {
        assert!(calls.contains(want), "manca «{want}» in:\n{calls}");
    }

    // Seconda volta (app aggiornata): gruppo già presente, binario nuovo.
    std::fs::write(&bin, "versione 2").unwrap();
    let sum2 = sha256_of(&[&bin, &plist]).unwrap();
    assert_eq!(sb.run(SCRIPT, &["install", b, p, "tester", &sum2], true).0, 0);
    assert_eq!(std::fs::read_to_string(&installed).unwrap(), "versione 2");
    assert_eq!(sb.calls().matches("-o create").count(), 1);

    // Alterato dopo il calcolo dell'app: niente sostituito, niente .new rimasti.
    std::fs::write(&bin, "maligno").unwrap();
    assert_eq!(sb.run(SCRIPT, &["install", b, p, "tester", &sum2], true).0, 3);
    assert_eq!(std::fs::read_to_string(&installed).unwrap(), "versione 2");
    assert!(!sb.file("Library/PrivilegedHelperTools/zycon-vpnd.new").exists());
    assert_eq!(sb.run(SCRIPT, &["install", b, p, "root", &sum2], true).0, 4);

    std::fs::create_dir_all(sb.file("Library/Application Support/zycon-vpnd/keys")).unwrap();
    assert_eq!(sb.run(SCRIPT, &["uninstall"], true).0, 0);
    assert!(!installed.exists() && !daemon.exists());
    assert!(sb.file("Library/Application Support/zycon-vpnd/keys").exists());
    assert_eq!(sb.run(SCRIPT, &["uninstall", "--purge"], true).0, 0);
    assert!(!sb.file("Library/Application Support/zycon-vpnd").exists());
    assert!(sb.calls().contains("dseditgroup -o delete zycon-vpn"));
}
