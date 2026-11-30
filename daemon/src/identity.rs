//! `identity.*`: la privata resta nel servizio, all'app torna solo la pubblica.

use defguard_wireguard_rs::key::Key;
use shared_proto::{EnsureResult, ErrorBody, ErrorCode, PublicKeyResult};

use crate::caller::Caller;
use crate::keystore::KeyStore;

fn internal(e: std::io::Error) -> ErrorBody {
    log::error!("archivio chiavi: {e}");
    ErrorBody::new(ErrorCode::Internal, format!("archivio chiavi: {e}"))
}

/// `"<server-host>#<user-id>"`: non vuoto, al massimo 255 byte, niente caratteri di controllo.
pub fn check_account(account: &str) -> Result<(), ErrorBody> {
    let ok = !account.is_empty()
        && account.len() <= 255
        && account.contains('#')
        && !account.chars().any(char::is_control);
    if ok {
        Ok(())
    } else {
        Err(ErrorBody::new(ErrorCode::BadRequest, "account atteso nel formato <server-host>#<user-id>"))
    }
}

pub fn ensure(store: &KeyStore, who: &Caller, account: &str) -> Result<EnsureResult, ErrorBody> {
    check_account(account)?;
    if let Some(key) = store.load(&who.owner, account).map_err(internal)? {
        return Ok(EnsureResult { public_key: key.public_key().to_string(), created: false });
    }
    let key = Key::generate();
    store.save(&who.owner, account, &key).map_err(internal)?;
    log::info!("nuova identità per {account} di {who}");
    Ok(EnsureResult { public_key: key.public_key().to_string(), created: true })
}

pub fn private(store: &KeyStore, who: &Caller, account: &str) -> Result<Key, ErrorBody> {
    check_account(account)?;
    store.load(&who.owner, account).map_err(internal)?.ok_or_else(|| {
        ErrorBody::new(ErrorCode::NoIdentity, format!("nessuna chiave per {account} su questo utente"))
    })
}

pub fn get(store: &KeyStore, who: &Caller, account: &str) -> Result<PublicKeyResult, ErrorBody> {
    let key = private(store, who, account)?;
    Ok(PublicKeyResult { public_key: key.public_key().to_string() })
}

pub fn import(
    store: &KeyStore,
    who: &Caller,
    account: &str,
    private_key: &str,
) -> Result<PublicKeyResult, ErrorBody> {
    check_account(account)?;
    let key = match Key::try_from(private_key.trim()) {
        Ok(k) if private_key.trim().len() == 44 => k,
        _ => return Err(ErrorBody::new(ErrorCode::BadRequest, "chiave privata non valida")),
    };
    store.save(&who.owner, account, &key).map_err(internal)?;
    log::info!("identità importata per {account} di {who}");
    Ok(PublicKeyResult { public_key: key.public_key().to_string() })
}

pub fn forget(store: &KeyStore, who: &Caller, account: &str) -> Result<(), ErrorBody> {
    check_account(account)?;
    if store.delete(&who.owner, account).map_err(internal)? {
        log::info!("identità cancellata per {account} di {who}");
    }
    Ok(())
}
