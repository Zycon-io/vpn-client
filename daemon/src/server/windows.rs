//! Named pipe `\\.\pipe\zycon-vpnd` con ACL SYSTEM + Administrators + utenti interattivi,
//! client remoti rifiutati; ogni connessione è identificata dal SID del client.

use std::io;
use std::os::windows::io::AsRawHandle;
use std::sync::Arc;

use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;

use crate::dispatch::Daemon;
use crate::winsec::{PIPE_SDDL, SecurityDescriptor};

fn create(name: &str, first: bool) -> io::Result<NamedPipeServer> {
    let sd = SecurityDescriptor::from_sddl(PIPE_SDDL)?;
    let mut attrs = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: sd.as_ptr(),
        bInheritHandle: 0,
    };
    let mut options = ServerOptions::new();
    options.first_pipe_instance(first).reject_remote_clients(true);
    // SAFETY: `attrs` e il descrittore restano validi per tutta la chiamata.
    unsafe { options.create_with_security_attributes_raw(name, (&raw mut attrs).cast()) }
}

/// Crea la prima istanza: fallisce se un altro processo possiede già il nome.
pub fn bind(name: &str) -> io::Result<NamedPipeServer> {
    create(name, true)
}

pub async fn run(name: String, first: NamedPipeServer, daemon: Arc<Daemon>) -> io::Result<()> {
    let mut server = first;
    loop {
        server.connect().await?;
        let connected = server;
        server = create(&name, false)?;
        let handle = connected.as_raw_handle();
        let caller = match super::win_identity::caller(handle) {
            Ok(c) => c,
            Err(e) => {
                log::warn!("identità del client della pipe illeggibile: {e}");
                continue;
            }
        };
        tokio::spawn(super::serve(connected, daemon.clone(), caller));
    }
}
