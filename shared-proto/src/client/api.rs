//! Metodi tipizzati del client, uno per metodo del contratto.

use std::io::{Read, Write};

use super::{Client, ClientError};
use crate::envelope::{ErrorBody, ErrorCode};
use crate::methods::*;
use crate::state::TunnelStatus;
use crate::PROTOCOL_VERSION;

impl<S: Read + Write> Client<S> {
    /// `daemon.hello`; verifica anche che il servizio parli la stessa versione.
    pub fn hello(&mut self) -> Result<HelloResult, ClientError> {
        let result: HelloResult =
            self.call(DAEMON_HELLO, &HelloParams { protocol: PROTOCOL_VERSION })?;
        if result.protocol != PROTOCOL_VERSION {
            let msg = format!("servizio a protocollo {}, app a {PROTOCOL_VERSION}", result.protocol);
            return Err(ClientError::Daemon(ErrorBody::new(ErrorCode::ProtocolMismatch, msg)));
        }
        Ok(result)
    }

    pub fn identity_ensure(&mut self, account: &str) -> Result<EnsureResult, ClientError> {
        self.call(IDENTITY_ENSURE, &AccountParams { account: account.into() })
    }

    pub fn identity_get(&mut self, account: &str) -> Result<PublicKeyResult, ClientError> {
        self.call(IDENTITY_GET, &AccountParams { account: account.into() })
    }

    pub fn identity_import(
        &mut self,
        account: &str,
        private_key: &str,
    ) -> Result<PublicKeyResult, ClientError> {
        let params = ImportParams { account: account.into(), private_key: private_key.into() };
        self.call(IDENTITY_IMPORT, &params)
    }

    pub fn identity_forget(&mut self, account: &str) -> Result<(), ClientError> {
        let _: Empty = self.call(IDENTITY_FORGET, &AccountParams { account: account.into() })?;
        Ok(())
    }

    pub fn tunnel_up(
        &mut self,
        account: &str,
        connection_id: u64,
        conf: &str,
    ) -> Result<TunnelUpResult, ClientError> {
        let params =
            TunnelUpParams { account: account.into(), connection_id, conf: conf.into() };
        self.call(TUNNEL_UP, &params)
    }

    pub fn tunnel_down(&mut self) -> Result<(), ClientError> {
        let _: Empty = self.call(TUNNEL_DOWN, &Empty {})?;
        Ok(())
    }

    pub fn tunnel_status(&mut self) -> Result<TunnelStatus, ClientError> {
        self.call(TUNNEL_STATUS, &Empty {})
    }
}
