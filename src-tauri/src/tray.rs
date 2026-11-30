//! Icona nel vassoio: stato, connetti (ultima connessione) / disconnetti,
//! apri, esci. Testi nella lingua dell'interfaccia.

use std::sync::Arc;

use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

use crate::core::AppCore;
use crate::tunnel::Phase;
use crate::tray_text::{phase_key, text};

const TRAY_ID: &str = "main";

fn menu(app: &AppHandle, core: &AppCore) -> tauri::Result<(Menu<Wry>, String, Phase)> {
    let lang = core.api.language();
    let snap = core.tracker.snapshot();
    let mut status = text(&lang, phase_key(snap.phase)).to_owned();
    if let Some(a) = &snap.active {
        status = format!("{status} — {}", a.connection_name);
    }
    let up = matches!(snap.phase, Phase::Waiting | Phase::Connected);
    let last = core.settings.get().last_connection;
    let connect_label = match &last {
        Some(l) => format!("{} «{}»", text(&lang, "connect"), l.connection_name),
        None => text(&lang, "connect").to_owned(),
    };
    let can_connect = !up && last.is_some() && snap.phase == Phase::Down;
    let items = Menu::with_items(app, &[
        &MenuItem::with_id(app, "status", &status, false, None::<&str>)?,
        &PredefinedMenuItem::separator(app)?,
        &MenuItem::with_id(app, "connect", connect_label, can_connect, None::<&str>)?,
        &MenuItem::with_id(app, "disconnect", text(&lang, "disconnect"), up, None::<&str>)?,
        &PredefinedMenuItem::separator(app)?,
        &MenuItem::with_id(app, "open", text(&lang, "open"), true, None::<&str>)?,
        &MenuItem::with_id(app, "quit", text(&lang, "quit"), true, None::<&str>)?,
    ])?;
    Ok((items, format!("Zycon VPN — {status}"), snap.phase))
}

fn icon(phase: Phase) -> Image<'static> {
    match phase {
        Phase::Connected => tauri::include_image!("icons/tray-connected.png"),
        Phase::Waiting | Phase::Connecting | Phase::Disconnecting => tauri::include_image!("icons/tray-waiting.png"),
        Phase::Down | Phase::ServiceUnavailable => tauri::include_image!("icons/tray-disconnected.png"),
    }
}

pub fn show_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn create(app: &AppHandle, core: &AppCore) -> tauri::Result<()> {
    let (items, tooltip, phase) = menu(app, core)?;
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon(phase))
        .tooltip(tooltip)
        .menu(&items)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| on_menu(app, event.id().as_ref()))
        .build(app)?;
    Ok(())
}

pub fn refresh(app: &AppHandle, core: &AppCore) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return };
    if let Ok((items, tooltip, phase)) = menu(app, core) {
        let _ = tray.set_menu(Some(items));
        let _ = tray.set_tooltip(Some(tooltip));
        let _ = tray.set_icon(Some(icon(phase)));
    }
}

fn on_menu(app: &AppHandle, id: &str) {
    let core = app.state::<Arc<AppCore>>().inner().clone();
    match id {
        "open" => show_window(app),
        // Uscita pulita: il tunnel non resta su senza l'app che lo mostra.
        "quit" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if core.tracker.snapshot().connection_id.is_some() {
                    let _ = tokio::time::timeout(std::time::Duration::from_secs(5), core.disconnect()).await;
                }
                app.exit(0);
            });
        }
        "disconnect" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = core.disconnect().await {
                    crate::events::report_error(&app, &e);
                }
            });
        }
        "connect" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let Some(l) = core.settings.get().last_connection else { return };
                let result = match core.account().await {
                    Ok(account) if account == l.account => core.connect(l.project_id, l.connection_id).await,
                    Ok(_) => Ok(()),
                    Err(e) => Err(e),
                };
                if let Err(e) = result {
                    crate::events::report_error(&app, &e);
                }
            });
        }
        _ => {}
    }
}
