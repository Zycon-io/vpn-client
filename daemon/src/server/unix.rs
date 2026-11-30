//! Socket Unix: proprietario root, gruppo `zycon-vpn`, modo 0660; ogni connessione è
//! autenticata con `SO_PEERCRED` (Linux) / `getpeereid` (macOS).

use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::Path;
use std::sync::Arc;

use nix::sys::stat::{Mode, umask};
use nix::unistd::{Gid, Group, Uid, User, chown};
use shared_proto::{ErrorBody, ErrorCode};
use tokio::net::UnixListener;

use crate::caller::Caller;
use crate::dispatch::Daemon;

fn group_gid(name: &str) -> io::Result<Gid> {
    match Group::from_name(name).map_err(io::Error::from)? {
        Some(g) => Ok(g.gid),
        None => Err(io::Error::new(io::ErrorKind::NotFound, format!("gruppo {name} inesistente"))),
    }
}

/// Crea il socket già con i permessi giusti (umask durante il bind) e il gruppo.
pub fn bind(path: &Path, group: &str) -> io::Result<UnixListener> {
    let gid = group_gid(group)?;
    if let Ok(meta) = fs::symlink_metadata(path) {
        if !meta.file_type().is_socket() {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("{} non è un socket", path.display())));
        }
        fs::remove_file(path)?;
    }
    let old = umask(Mode::from_bits_truncate(0o177));
    let listener = UnixListener::bind(path);
    umask(old);
    let listener = listener?;
    chown(path, None, Some(gid)).map_err(io::Error::from)?;
    fs::set_permissions(path, Permissions::from_mode(0o660))?;
    Ok(listener)
}

/// root, oppure utente con `group` come gruppo primario o fra i membri.
fn authorized(uid: u32, group: &str) -> bool {
    if uid == 0 {
        return true;
    }
    let (Ok(Some(user)), Ok(Some(grp))) = (User::from_uid(Uid::from_raw(uid)), Group::from_name(group)) else {
        return false;
    };
    user.gid == grp.gid || grp.mem.iter().any(|m| m == &user.name)
}

pub async fn run(listener: UnixListener, group: String, daemon: Arc<Daemon>) -> io::Result<()> {
    loop {
        let (stream, _) = listener.accept().await?;
        let cred = match stream.peer_cred() {
            Ok(c) => c,
            Err(e) => {
                log::warn!("credenziali del chiamante illeggibili: {e}");
                continue;
            }
        };
        let caller = Caller {
            owner: cred.uid().to_string(),
            pid: cred.pid().and_then(|p| u32::try_from(p).ok()),
        };
        let d = daemon.clone();
        let group = group.clone();
        tokio::spawn(async move {
            let uid = cred.uid();
            let ok = tokio::task::spawn_blocking(move || authorized(uid, &group)).await.unwrap_or(false);
            if ok {
                crate::server::serve(stream, d, caller).await;
            } else {
                log::warn!("rifiutato {caller}: non è nel gruppo autorizzato");
                let error = ErrorBody::new(ErrorCode::NotAuthorized, "utente non autorizzato");
                crate::server::refuse(stream, error).await;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autorizzazione_per_gruppo() {
        let me = Uid::current();
        let user = User::from_uid(me).unwrap().unwrap();
        let primary = Group::from_gid(user.gid).unwrap().unwrap();
        assert!(authorized(me.as_raw(), &primary.name));
        assert!(authorized(0, "gruppo-che-non-esiste"));
        assert!(!authorized(me.as_raw(), "gruppo-che-non-esiste"));
        if let Ok(Some(nobody)) = User::from_name("nobody") {
            assert!(!authorized(nobody.uid.as_raw(), "root"));
        }
    }
}
