//! Server del protocollo: una riga JSON per richiesta, risposte nello stesso ordine.

#[cfg(unix)]
pub mod unix;
#[cfg(windows)]
mod win_identity;
#[cfg(windows)]
pub mod windows;

use std::sync::Arc;

use shared_proto::{ErrorBody, ErrorCode, MAX_FRAME, Response};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

use crate::caller::Caller;
use crate::dispatch::{self, Daemon};

async fn send<W: AsyncWrite + Unpin>(w: &mut W, response: &Response) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(response).map_err(std::io::Error::other)?;
    line.push(b'\n');
    w.write_all(&line).await?;
    w.flush().await
}

/// Risponde e chiude: usato per chi non è autorizzato.
#[cfg(unix)]
pub async fn refuse<S: AsyncWrite + Unpin>(mut stream: S, error: ErrorBody) {
    let _ = send(&mut stream, &Response::failure(None, error)).await;
    let _ = stream.shutdown().await;
}

/// Serve una connessione già autenticata fino alla chiusura.
pub async fn serve<S>(stream: S, daemon: Arc<Daemon>, caller: Caller)
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let (read_half, mut write_half) = tokio::io::split(stream);
    let mut reader = BufReader::new(read_half);
    loop {
        let mut line = Vec::new();
        let n = match (&mut reader).take(MAX_FRAME as u64).read_until(b'\n', &mut line).await {
            Ok(n) => n,
            Err(e) => {
                log::debug!("lettura da {caller}: {e}");
                return;
            }
        };
        if n == 0 {
            return;
        }
        if line.last() != Some(&b'\n') {
            let error = ErrorBody::new(ErrorCode::BadRequest, "riga oltre 64 KiB o troncata");
            let _ = send(&mut write_half, &Response::failure(None, error)).await;
            return;
        }
        line.pop();
        let (d, who) = (daemon.clone(), caller.clone());
        let response = match tokio::task::spawn_blocking(move || dispatch::handle(&d, &who, &line)).await {
            Ok(r) => r,
            Err(e) => {
                log::error!("richiesta di {caller} interrotta: {e}");
                Response::failure(None, ErrorBody::new(ErrorCode::Internal, "errore interno"))
            }
        };
        if let Err(e) = send(&mut write_half, &response).await {
            log::debug!("scrittura verso {caller}: {e}");
            return;
        }
    }
}
