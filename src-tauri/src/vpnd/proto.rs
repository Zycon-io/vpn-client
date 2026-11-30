//! [`VpnService`] col client sincrono di `shared-proto`, una connessione per
//! chiamata su un thread bloccante (il servizio può riavviarsi fra due chiamate).

use async_trait::async_trait;
use shared_proto::{Client, ClientError, ErrorCode, TunnelStatus};
use zeroize::Zeroizing;

use super::{ServiceInfo, VpnService};
use crate::error::{codes, AppError, AppResult};

pub struct ProtoService {
    endpoint: String,
}

impl ProtoService {
    pub fn new(endpoint: impl Into<String>) -> Self {
        Self { endpoint: endpoint.into() }
    }

    pub fn system() -> Self {
        Self::new(shared_proto::DEFAULT_ENDPOINT)
    }

    async fn run<T, F>(&self, f: F) -> AppResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&mut Client) -> Result<T, ClientError> + Send + 'static,
    {
        let endpoint = self.endpoint.clone();
        tokio::task::spawn_blocking(move || {
            let mut client = Client::connect(&endpoint)?;
            f(&mut client)
        })
        .await
        .map_err(|e| AppError::new(codes::INTERNAL).with_detail(e.to_string()))?
        .map_err(map_error)
    }
}

pub(crate) fn map_error(e: ClientError) -> AppError {
    match e {
        ClientError::Io(io) if io.kind() == std::io::ErrorKind::PermissionDenied => {
            AppError::new("service_permission").with_detail(io.to_string())
        }
        ClientError::Io(io) => AppError::new(codes::SERVICE_UNAVAILABLE).with_detail(io.to_string()),
        ClientError::Daemon(body) => AppError::new(body.code.as_str()).with_detail(body.message),
        ClientError::Protocol(msg) => AppError::new(codes::INVALID_RESPONSE).with_detail(msg),
    }
}

#[async_trait]
impl VpnService for ProtoService {
    async fn hello(&self) -> AppResult<ServiceInfo> {
        let r = self.run(|c| c.hello()).await?;
        Ok(ServiceInfo { protocol: r.protocol, version: r.version, platform: r.platform })
    }

    async fn identity_ensure(&self, account: &str) -> AppResult<String> {
        let account = account.to_owned();
        Ok(self.run(move |c| c.identity_ensure(&account)).await?.public_key)
    }

    async fn identity_get(&self, account: &str) -> AppResult<Option<String>> {
        let account = account.to_owned();
        match self.run(move |c| c.identity_get(&account)).await {
            Ok(r) => Ok(Some(r.public_key)),
            Err(e) if e.is(ErrorCode::NoIdentity.as_str()) => Ok(None),
            Err(e) => Err(e),
        }
    }

    async fn identity_import(&self, account: &str, private_key: Zeroizing<String>) -> AppResult<String> {
        let account = account.to_owned();
        Ok(self.run(move |c| c.identity_import(&account, &private_key)).await?.public_key)
    }

    async fn identity_forget(&self, account: &str) -> AppResult<()> {
        let account = account.to_owned();
        self.run(move |c| c.identity_forget(&account)).await
    }

    async fn tunnel_up(&self, account: &str, connection_id: u64, conf: String) -> AppResult<String> {
        let account = account.to_owned();
        Ok(self.run(move |c| c.tunnel_up(&account, connection_id, &conf)).await?.interface)
    }

    async fn tunnel_down(&self) -> AppResult<()> {
        self.run(|c| c.tunnel_down()).await
    }

    async fn tunnel_status(&self) -> AppResult<TunnelStatus> {
        self.run(|c| c.tunnel_status()).await
    }
}

#[cfg(test)]
#[path = "proto_tests.rs"]
mod tests;
