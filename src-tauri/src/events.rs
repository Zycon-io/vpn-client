//! Eventi verso la UI e controllo periodico del tunnel.
//!
//! - `vpn-state` (VpnSnapshot) a ogni cambio di stato;
//! - `session-expired` (AppError) quando il server rifiuta il refresh;
//! - `vpn-error` (AppError) per azioni partite dal vassoio.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use crate::core::AppCore;
use crate::error::AppError;
use crate::tunnel::VpnSnapshot;

const TICK: Duration = Duration::from_secs(3);
/// Ogni quanti giri si chiede lo stato anche al cloud.
const SERVER_EVERY: u32 = 5;

pub fn report_error(app: &AppHandle, error: &AppError) {
    let _ = app.emit("vpn-error", error);
    crate::tray::show_window(app);
}

pub fn start(app: &AppHandle, core: Arc<AppCore>) {
    let last: Arc<Mutex<Option<VpnSnapshot>>> = Arc::default();
    let handle = app.clone();
    let tray_core = core.clone();
    core.set_notifier(Arc::new(move |snap: &VpnSnapshot| {
        let mut prev = last.lock().unwrap();
        if prev.as_ref() == Some(snap) {
            return;
        }
        let phase_changed = prev.as_ref().map(|p| (p.phase, p.active.clone())) != Some((snap.phase, snap.active.clone()));
        *prev = Some(snap.clone());
        drop(prev);
        let _ = handle.emit("vpn-state", snap);
        if phase_changed {
            crate::tray::refresh(&handle, &tray_core);
        }
    }));

    let handle = app.clone();
    let auth = core.auth.clone();
    core.api.session.set_listener(Arc::new(move |reason: &AppError| {
        let _ = handle.emit("session-expired", reason);
        let auth = auth.clone();
        tauri::async_runtime::spawn(async move { auth.forget_user().await });
    }));

    tauri::async_runtime::spawn(async move {
        let mut tick: u32 = 0;
        loop {
            core.refresh_status().await;
            if tick.is_multiple_of(SERVER_EVERY) {
                core.refresh_server_status().await;
            }
            core.notify();
            tick = tick.wrapping_add(1);
            tokio::time::sleep(TICK).await;
        }
    });
}
