//! Client sincrono del servizio. Nell'app Tauri va usato dentro
//! `tauri::async_runtime::spawn_blocking` (o un thread dedicato).

mod api;
mod transport;

use std::io::{self, BufReader, Read, Write};

use serde::{Serialize, de::DeserializeOwned};

use crate::envelope::{ErrorBody, Request, Response};
use crate::framing::{read_frame, write_frame};

pub use transport::Stream;

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    /// Servizio non raggiungibile o connessione caduta.
    #[error("trasporto: {0}")]
    Io(#[from] io::Error),
    /// Il servizio ha risposto con un errore del contratto.
    #[error("servizio: {0}")]
    Daemon(ErrorBody),
    /// Risposta che non rispetta il contratto.
    #[error("risposta non valida: {0}")]
    Protocol(String),
}

/// Connessione aperta verso `zycon-vpnd`. Le chiamate sono in sequenza.
pub struct Client<S: Read + Write = Stream> {
    reader: BufReader<S>,
    next_id: u64,
}

impl Client<Stream> {
    /// Si collega all'indirizzo predefinito ([`crate::DEFAULT_ENDPOINT`]).
    pub fn connect_default() -> Result<Self, ClientError> {
        Self::connect(crate::DEFAULT_ENDPOINT)
    }

    /// Si collega a un socket Unix (percorso) o a una named pipe (`\\.\pipe\nome`).
    pub fn connect(endpoint: &str) -> Result<Self, ClientError> {
        Ok(Self::from_stream(transport::connect(endpoint)?))
    }
}

impl<S: Read + Write> Client<S> {
    pub fn from_stream(stream: S) -> Self {
        Self { reader: BufReader::new(stream), next_id: 1 }
    }

    /// Chiamata generica: invia `method` con `params` e decodifica `result`.
    pub fn call<P: Serialize, R: DeserializeOwned>(
        &mut self,
        method: &str,
        params: &P,
    ) -> Result<R, ClientError> {
        let id = self.next_id;
        self.next_id += 1;
        let params = serde_json::to_value(params).map_err(|e| ClientError::Protocol(e.to_string()))?;
        let request = Request { id, method: method.to_owned(), params };
        write_frame(self.reader.get_mut(), &request)?;
        let line = read_frame(&mut self.reader)?
            .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "servizio chiuso"))?;
        let response: Response =
            serde_json::from_slice(&line).map_err(|e| ClientError::Protocol(e.to_string()))?;
        if response.id != Some(id) {
            return Err(ClientError::Protocol(format!("id {:?} invece di {id}", response.id)));
        }
        match (response.ok, response.result, response.error) {
            (true, Some(result), _) => {
                serde_json::from_value(result).map_err(|e| ClientError::Protocol(e.to_string()))
            }
            (false, _, Some(error)) => Err(ClientError::Daemon(error)),
            _ => Err(ClientError::Protocol("busta senza result né error".into())),
        }
    }
}
