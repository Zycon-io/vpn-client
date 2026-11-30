//! Un solo tunnel alla volta: alzare, abbassare, leggere lo stato.
//! Le operazioni sono bloccanti (netlink, DLL): il chiamante le esegue fuori dal reattore.

mod backend;
mod dns;
mod lan;
#[cfg(target_os = "linux")]
mod linux_link;
mod prefix;
mod routing;
mod status;

use defguard_wireguard_rs::key::Key;
use shared_proto::{ErrorBody, ErrorCode, TunnelStatus};

use crate::conf::WgConf;
use crate::platform;

struct Active {
    api: backend::Api,
    interface: String,
    connection_id: u64,
    endpoint_routes: Vec<String>,
    /// Reti del `.conf` non instradate perché coincidono con la rete locale.
    skipped_routes: Vec<String>,
}

#[derive(Default)]
pub struct Tunnel {
    active: Option<Active>,
}

fn failed(msg: impl Into<String>) -> ErrorBody {
    ErrorBody::new(ErrorCode::TunnelFailed, msg)
}

impl Tunnel {
    pub fn up(&mut self, connection_id: u64, conf: &WgConf, private: &Key) -> Result<String, ErrorBody> {
        if let Some(a) = &self.active {
            let msg = format!("tunnel già attivo su {} (connessione {})", a.interface, a.connection_id);
            return Err(ErrorBody::new(ErrorCode::AlreadyUp, msg));
        }
        let interface = platform::interface_name(connection_id)
            .map_err(|m| ErrorBody::new(ErrorCode::BadRequest, m))?;
        let local = lan::local_subnets();
        let mut api = backend::create(&interface).map_err(failed)?;
        let configured = match backend::configure(&api, &interface, conf, private, &local) {
            Ok(configured) => configured,
            Err(e) => {
                if let Err(cleanup) = backend::remove(&mut api, &interface, &[]) {
                    log::error!("pulizia di {interface} dopo l'errore: {cleanup}");
                }
                return Err(failed(e));
            }
        };
        log::info!("tunnel su {interface} per la connessione {connection_id}");
        let skipped_routes = configured.skipped.iter().map(ToString::to_string).collect();
        let endpoint_routes = configured.endpoint_routes;
        let active = Active { api, interface: interface.clone(), connection_id, endpoint_routes, skipped_routes };
        self.active = Some(active);
        Ok(interface)
    }

    /// Idempotente: senza tunnel non fa niente.
    pub fn down(&mut self) -> Result<(), ErrorBody> {
        let Some(mut active) = self.active.take() else {
            return Ok(());
        };
        backend::remove(&mut active.api, &active.interface, &active.endpoint_routes).map_err(|e| {
            failed(format!("rimozione di {}: {e}", active.interface))
        })?;
        log::info!("tunnel {} abbassato", active.interface);
        Ok(())
    }

    pub fn status(&self) -> Result<TunnelStatus, ErrorBody> {
        let Some(active) = &self.active else {
            return Ok(TunnelStatus::down());
        };
        let host = backend::read(&active.api).map_err(failed)?;
        let mut status = status::from_host(&host, &active.interface, active.connection_id);
        status.skipped_routes = active.skipped_routes.clone();
        Ok(status)
    }
}
