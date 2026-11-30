use std::os::unix::fs::PermissionsExt;

use defguard_wireguard_rs::key::Key;

use super::KeyStore;

#[test]
fn salva_legge_cancella_con_permessi_stretti() {
    let dir = tempfile::tempdir().unwrap();
    let store = KeyStore::open(dir.path()).unwrap();
    let key = Key::generate();
    assert!(store.load("1000", "console.zycon.io#42").unwrap().is_none());
    store.save("1000", "console.zycon.io#42", &key).unwrap();
    let back = store.load("1000", "console.zycon.io#42").unwrap().unwrap();
    assert_eq!(back.as_array(), key.as_array());

    let user_dir = dir.path().join("keys/1000");
    let file = std::fs::read_dir(&user_dir).unwrap().next().unwrap().unwrap().path();
    assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(std::fs::metadata(&user_dir).unwrap().permissions().mode() & 0o777, 0o700);

    assert!(store.delete("1000", "console.zycon.io#42").unwrap());
    assert!(!store.delete("1000", "console.zycon.io#42").unwrap());
}

#[test]
fn chiavi_legate_all_utente() {
    let dir = tempfile::tempdir().unwrap();
    let store = KeyStore::open(dir.path()).unwrap();
    store.save("1000", "a#1", &Key::generate()).unwrap();
    assert!(store.load("1001", "a#1").unwrap().is_none());
    assert!(store.load("../1000", "a#1").is_err());
}

#[test]
fn rifiuta_file_leggibile_da_altri() {
    let dir = tempfile::tempdir().unwrap();
    let store = KeyStore::open(dir.path()).unwrap();
    store.save("0", "a#1", &Key::generate()).unwrap();
    let file = std::fs::read_dir(dir.path().join("keys/0")).unwrap().next().unwrap().unwrap().path();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(store.load("0", "a#1").is_err());
}
