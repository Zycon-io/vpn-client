//! Le buste e il client rispettano il formato del contratto.

use std::io::{self, Cursor, Read, Write};

use serde_json::json;
use shared_proto::*;

/// Flusso finto: legge le risposte preparate, raccoglie ciò che il client scrive.
struct Fake {
    input: Cursor<Vec<u8>>,
    output: Vec<u8>,
}

impl Read for Fake {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.input.read(buf)
    }
}

impl Write for Fake {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.output.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn client_with(lines: &str) -> Client<Fake> {
    let fake = Fake { input: Cursor::new(lines.as_bytes().to_vec()), output: Vec::new() };
    Client::from_stream(fake)
}

#[test]
fn buste_come_nel_contratto() {
    let ok = Response::success(7, json!({"interface": "zycon12"}));
    assert_eq!(
        serde_json::to_value(&ok).unwrap(),
        json!({"id": 7, "ok": true, "result": {"interface": "zycon12"}})
    );
    let err = Response::failure(Some(7), ErrorBody::new(ErrorCode::ConfRejected, "PostUp"));
    assert_eq!(
        serde_json::to_value(&err).unwrap(),
        json!({"id": 7, "ok": false, "error": {"code": "conf_rejected", "message": "PostUp"}})
    );
    let req: Request = serde_json::from_str(r#"{"id":3,"method":"tunnel.down"}"#).unwrap();
    assert_eq!(req.params, serde_json::Value::Null);
    let code: ErrorCode = serde_json::from_str(r#""codice_futuro""#).unwrap();
    assert_eq!(code, ErrorCode::Unknown);
}

#[test]
fn client_invia_e_decodifica() {
    let mut c = client_with(
        "{\"id\":1,\"ok\":true,\"result\":{\"protocol\":1,\"version\":\"0.1.0\",\"platform\":\"linux\"}}\n\
         {\"id\":2,\"ok\":false,\"error\":{\"code\":\"no_identity\",\"message\":\"manca\"}}\n",
    );
    assert_eq!(c.hello().unwrap().platform, "linux");
    match c.identity_get("console.zycon.io#42") {
        Err(ClientError::Daemon(e)) => assert_eq!(e.code, ErrorCode::NoIdentity),
        other => panic!("atteso no_identity, avuto {other:?}"),
    }
}

#[test]
fn client_rifiuta_id_sbagliato_e_protocollo_diverso() {
    let mut c = client_with("{\"id\":9,\"ok\":true,\"result\":{}}\n");
    assert!(matches!(c.tunnel_down(), Err(ClientError::Protocol(_))));
    let mut c = client_with(
        "{\"id\":1,\"ok\":true,\"result\":{\"protocol\":2,\"version\":\"9\",\"platform\":\"linux\"}}\n",
    );
    match c.hello() {
        Err(ClientError::Daemon(e)) => assert_eq!(e.code, ErrorCode::ProtocolMismatch),
        other => panic!("atteso protocol_mismatch, avuto {other:?}"),
    }
}

#[test]
fn import_non_mostra_la_privata() {
    let p = ImportParams { account: "a#1".into(), private_key: "SEGRETO".into() };
    assert!(!format!("{p:?}").contains("SEGRETO"));
}
