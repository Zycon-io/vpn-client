//! Avvio e arresto del servizio: archivio chiavi, trasporto, tunnel abbassato in uscita.

use std::future::Future;
use std::io;
use std::sync::{Arc, Mutex};

use crate::cli::Options;
use crate::dispatch::Daemon;
use crate::keystore::KeyStore;
use crate::server;

/// Serve finché `shutdown` non si completa, poi abbassa il tunnel.
pub async fn run(opts: Options, shutdown: impl Future<Output = ()>) -> io::Result<()> {
    let store = KeyStore::open(&opts.state_dir)?;
    let daemon = Arc::new(Daemon { store, tunnel: Mutex::default() });
    log::info!("zycon-vpnd {} su {}", env!("CARGO_PKG_VERSION"), opts.endpoint);

    #[cfg(unix)]
    let result = {
        let path = std::path::PathBuf::from(&opts.endpoint);
        let listener = server::unix::bind(&path, &opts.group)?;
        let result = tokio::select! {
            r = server::unix::run(listener, opts.group.clone(), daemon.clone()) => r,
            () = shutdown => Ok(()),
        };
        let _ = std::fs::remove_file(&path);
        result
    };
    #[cfg(windows)]
    let result = {
        let first = server::windows::bind(&opts.endpoint)?;
        tokio::select! {
            r = server::windows::run(opts.endpoint.clone(), first, daemon.clone()) => r,
            () = shutdown => Ok(()),
        }
    };

    let d = daemon.clone();
    let down = tokio::task::spawn_blocking(move || d.tunnel.lock().unwrap_or_else(|e| e.into_inner()).down());
    match down.await {
        Ok(Err(e)) => log::error!("arresto: {e}"),
        Err(e) => log::error!("arresto: {e}"),
        Ok(Ok(())) => {}
    }
    log::info!("zycon-vpnd fermato");
    result
}

/// SIGTERM (systemd, launchd) o SIGINT; su Windows in console Ctrl+C.
pub async fn os_shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let (Ok(mut term), Ok(mut int)) = (signal(SignalKind::terminate()), signal(SignalKind::interrupt())) else {
            log::error!("segnali non disponibili: il servizio si ferma solo col processo");
            return std::future::pending().await;
        };
        tokio::select! {
            _ = term.recv() => {}
            _ = int.recv() => {}
        }
    }
    #[cfg(windows)]
    {
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}
