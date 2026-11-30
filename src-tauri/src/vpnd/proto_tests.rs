//! ProtoService contro un servizio finto su socket Unix (stesso formato a righe).

use super::*;
use crate::vpnd::TunnelState;

#[cfg(unix)]
mod unix {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;

    use serde_json::{json, Value};

    use super::*;

    /// Risponde a ogni richiesta in base al metodo, finché il test finisce.
    fn fake_daemon(dir: &tempfile::TempDir) -> String {
        let path = dir.path().join("vpnd.sock");
        let listener = UnixListener::bind(&path).unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut line = String::new();
                BufReader::new(stream.try_clone().unwrap()).read_line(&mut line).unwrap();
                let req: Value = serde_json::from_str(&line).unwrap();
                let id = req["id"].clone();
                let reply = match req["method"].as_str().unwrap() {
                    "daemon.hello" => json!({"id": id, "ok": true,
                        "result": {"protocol": 1, "version": "0.1.0", "platform": "linux"}}),
                    "identity.get" => json!({"id": id, "ok": false,
                        "error": {"code": "no_identity", "message": "nessuna chiave"}}),
                    "identity.ensure" => json!({"id": id, "ok": true,
                        "result": {"public_key": "PUB", "created": true}}),
                    "tunnel.up" => json!({"id": id, "ok": false,
                        "error": {"code": "conf_rejected", "message": "PostUp non ammesso"}}),
                    _ => json!({"id": id, "ok": true, "result": {"state": "down", "interface": null,
                        "connection_id": null, "latest_handshake_unix": null,
                        "rx_bytes": 0, "tx_bytes": 0, "endpoint": null}}),
                };
                stream.write_all(format!("{reply}\n").as_bytes()).unwrap();
            }
        });
        path.to_string_lossy().into_owned()
    }

    #[tokio::test]
    async fn metodi_ed_errori_del_servizio() {
        let dir = tempfile::tempdir().unwrap();
        let svc = ProtoService::new(fake_daemon(&dir));
        assert_eq!(svc.hello().await.unwrap().platform, "linux");
        assert_eq!(svc.identity_get("h#1").await.unwrap(), None);
        assert_eq!(svc.identity_ensure("h#1").await.unwrap(), "PUB");
        let e = svc.tunnel_up("h#1", 3, "[Interface]\n".into()).await.unwrap_err();
        assert_eq!(e.code, "conf_rejected");
        assert_eq!(e.detail.as_deref(), Some("PostUp non ammesso"));
        assert_eq!(svc.tunnel_status().await.unwrap().state, TunnelState::Down);
    }

    #[tokio::test]
    async fn servizio_assente() {
        let dir = tempfile::tempdir().unwrap();
        let svc = ProtoService::new(dir.path().join("manca.sock").to_string_lossy());
        assert_eq!(svc.tunnel_status().await.unwrap_err().code, "service_unavailable");
    }
}
