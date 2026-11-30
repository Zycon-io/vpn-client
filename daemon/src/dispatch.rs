//! Da una riga JSON a una risposta: decodifica, metodo, parametri tipizzati.
//! Bloccante (chiavi su disco, tunnel): va chiamata fuori dal reattore async.

use std::sync::Mutex;

use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use shared_proto::*;

use crate::caller::Caller;
use crate::keystore::KeyStore;
use crate::tunnel::Tunnel;
use crate::{conf, identity, platform};

pub struct Daemon {
    pub store: KeyStore,
    /// Serializza le operazioni su chiavi e tunnel (un solo tunnel per macchina).
    pub tunnel: Mutex<Tunnel>,
}

fn bad(msg: impl Into<String>) -> ErrorBody {
    ErrorBody::new(ErrorCode::BadRequest, msg)
}

fn params<T: DeserializeOwned>(value: Value) -> Result<T, ErrorBody> {
    let value = if value.is_null() { json!({}) } else { value };
    serde_json::from_value(value).map_err(|e| bad(format!("parametri: {e}")))
}

fn to_value<T: Serialize>(result: Result<T, ErrorBody>) -> Result<Value, ErrorBody> {
    result.and_then(|r| {
        serde_json::to_value(r).map_err(|e| ErrorBody::new(ErrorCode::Internal, e.to_string()))
    })
}

fn hello(p: HelloParams) -> Result<HelloResult, ErrorBody> {
    if p.protocol != PROTOCOL_VERSION {
        let msg = format!("il servizio parla il protocollo {PROTOCOL_VERSION}, l'app {}", p.protocol);
        return Err(ErrorBody::new(ErrorCode::ProtocolMismatch, msg));
    }
    let version = env!("CARGO_PKG_VERSION").to_owned();
    Ok(HelloResult { protocol: PROTOCOL_VERSION, version, platform: platform::name().into() })
}

fn tunnel_up(d: &Daemon, who: &Caller, p: TunnelUpParams) -> Result<TunnelUpResult, ErrorBody> {
    let wg = conf::parse(&p.conf).map_err(|e| match e {
        conf::ConfError::HasPrivateKey => ErrorBody::new(ErrorCode::ConfHasPrivateKey, e.to_string()),
        conf::ConfError::Rejected(m) => ErrorBody::new(ErrorCode::ConfRejected, m),
    })?;
    let mut tunnel = d.tunnel.lock().unwrap_or_else(|e| e.into_inner());
    let private = identity::private(&d.store, who, &p.account)?;
    let interface = tunnel.up(p.connection_id, &wg, &private)?;
    log::info!("{who} ha alzato {interface}");
    Ok(TunnelUpResult { interface })
}

fn route(d: &Daemon, who: &Caller, method: &str, p: Value) -> Result<Value, ErrorBody> {
    let tunnel = || d.tunnel.lock().unwrap_or_else(|e| e.into_inner());
    match method {
        DAEMON_HELLO => to_value(hello(params(p)?)),
        IDENTITY_ENSURE => {
            let p: AccountParams = params(p)?;
            let _guard = tunnel();
            to_value(identity::ensure(&d.store, who, &p.account))
        }
        IDENTITY_GET => to_value(identity::get(&d.store, who, &params::<AccountParams>(p)?.account)),
        IDENTITY_IMPORT => {
            let p: ImportParams = params(p)?;
            let _guard = tunnel();
            to_value(identity::import(&d.store, who, &p.account, &p.private_key))
        }
        IDENTITY_FORGET => {
            let p: AccountParams = params(p)?;
            let _guard = tunnel();
            to_value(identity::forget(&d.store, who, &p.account).map(|()| Empty {}))
        }
        TUNNEL_UP => to_value(tunnel_up(d, who, params(p)?)),
        TUNNEL_DOWN => {
            let _: Empty = params(p)?;
            to_value(tunnel().down().map(|()| Empty {}))
        }
        TUNNEL_STATUS => {
            let _: Empty = params(p)?;
            to_value(tunnel().status())
        }
        other => Err(bad(format!("metodo sconosciuto: {other}"))),
    }
}

/// Elabora una riga ricevuta da `who`.
pub fn handle(d: &Daemon, who: &Caller, line: &[u8]) -> Response {
    let request: Request = match serde_json::from_slice(line) {
        Ok(r) => r,
        Err(e) => return Response::failure(None, bad(format!("richiesta illeggibile: {e}"))),
    };
    match route(d, who, &request.method, request.params) {
        Ok(result) => Response::success(request.id, result),
        Err(error) => {
            log::debug!("{} da {who}: {error}", request.method);
            Response::failure(Some(request.id), error)
        }
    }
}
