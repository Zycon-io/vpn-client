//! Zycon VPN, app desktop (Tauri 2). Parla col backend (`/api/vpn/`) e con
//! il servizio privilegiato `zycon-vpnd`; la UI vede solo comandi ed eventi.

mod api;
mod auth;
mod commands;
mod core;
#[cfg(target_os = "linux")]
mod desktop_entry;
mod device;
mod diagnostics;
mod error;
mod events;
#[cfg(test)]
mod it_backend;
#[cfg(target_os = "linux")]
mod no_zoom;
#[cfg(test)]
mod it_tunnel;
mod projects;
mod secrets;
mod service_setup;
mod settings;
mod tray;
mod tray_text;
mod tunnel;
mod vpnd;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::{Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

use crate::core::AppCore;
use crate::settings::SettingsStore;
use crate::vpnd::ProtoService;

/// Argomento dell'avvio con il sistema: parte nel vassoio, senza finestra.
const HIDDEN_ARG: &str = "--hidden";

/// Senza icona nel vassoio (es. Linux senza AppIndicator) chiudere la finestra esce.
static TRAY_OK: AtomicBool = AtomicBool::new(false);

fn service() -> ProtoService {
    // Solo nelle build di sviluppo: un servizio di prova su un altro socket.
    #[cfg(debug_assertions)]
    if let Ok(endpoint) = std::env::var("ZYCON_VPND_ENDPOINT") {
        return ProtoService::new(endpoint);
    }
    ProtoService::system()
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let settings = SettingsStore::open(&app.path().app_config_dir()?);
    let (store, keyring_problem) = secrets::system_store();
    let core = Arc::new(AppCore::new(settings, store, Arc::new(service()), keyring_problem.clone()));
    core.diag.log(format!("avvio {} su {}", app.package_info().version, std::env::consts::OS));
    if let Some(why) = keyring_problem {
        core.diag.log(format!("portachiavi non disponibile, token solo in memoria: {why}"));
    }
    #[cfg(target_os = "linux")]
    if let (Some(img), Ok(dir)) = (std::env::var_os("APPIMAGE"), app.path().data_dir()) {
        match desktop_entry::register(&dir, std::path::Path::new(&img)) {
            Ok(true) => core.diag.log("app registrata nel menu (AppImage)"),
            Ok(false) => {}
            Err(e) => core.diag.log(format!("registrazione nel menu non riuscita: {e}")),
        }
    }
    #[cfg(target_os = "linux")]
    no_zoom::lock(app)?;
    app.manage(core.clone());
    match tray::create(app.handle(), &core) {
        Ok(()) => TRAY_OK.store(true, Ordering::SeqCst),
        Err(e) => core.diag.log(format!("icona nel vassoio non disponibile: {e}")),
    }
    events::start(app.handle(), core);
    if std::env::args().any(|a| a == HIDDEN_ARG) && TRAY_OK.load(Ordering::SeqCst)
        && let Some(w) = app.get_webview_window("main") {
            w.hide()?;
        }
    Ok(())
}

pub fn run() {
    tauri::Builder::default()
        // Per prima: una seconda istanza porta in primo piano la prima.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| tray::show_window(app)))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_ARG])))
        .invoke_handler(command_handler!())
        .setup(setup)
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event
                && TRAY_OK.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                }
        })
        .run(tauri::generate_context!())
        .expect("avvio di Zycon VPN");
}
