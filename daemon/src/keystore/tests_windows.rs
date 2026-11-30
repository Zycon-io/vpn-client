//! DPAPI e ACL reali: girano sul runner `windows-latest` (utente amministratore).

use defguard_wireguard_rs::key::Key;

use super::KeyStore;

#[test]
fn dpapi_salva_legge_cancella() {
    let dir = tempfile::tempdir().unwrap();
    let store = KeyStore::open(dir.path()).unwrap();
    let owner = "S-1-5-21-1-2-3-1001";
    let key = Key::generate();
    assert!(store.load(owner, "a#1").unwrap().is_none());
    store.save(owner, "a#1", &key).unwrap();
    assert_eq!(store.load(owner, "a#1").unwrap().unwrap().as_array(), key.as_array());

    let file = std::fs::read_dir(dir.path().join("keys").join(owner)).unwrap().next().unwrap().unwrap();
    let on_disk = std::fs::read(file.path()).unwrap();
    assert!(!String::from_utf8_lossy(&on_disk).contains(&key.to_string()), "chiave in chiaro su disco");

    assert!(store.load("S-1-5-21-1-2-3-1002", "a#1").unwrap().is_none());
    assert!(store.delete(owner, "a#1").unwrap());
}
