//! Impostazioni: server, lingua, tema, avvio con il sistema.

use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

use crate::core::AppCore;
use crate::error::{codes, AppError, AppResult};
use crate::settings::{valid_language, valid_theme};

type Core<'a> = State<'a, Arc<AppCore>>;

#[derive(Serialize)]
pub struct SettingsView {
    pub server_url: String,
    pub language: String,
    pub theme: String,
    pub autostart: bool,
}

fn autostart_err(e: impl std::fmt::Display) -> AppError {
    AppError::new(codes::INTERNAL).with_detail(e.to_string())
}

#[tauri::command]
pub async fn settings_get(app: AppHandle, core: Core<'_>) -> AppResult<SettingsView> {
    let s = core.settings.get();
    let autostart = app.autolaunch().is_enabled().unwrap_or(false);
    Ok(SettingsView { server_url: core.api.origin(), language: s.language, theme: s.theme, autostart })
}

#[tauri::command]
pub async fn settings_set_server(core: Core<'_>, url: String) -> AppResult<String> {
    core.set_server(&url).await
}

#[tauri::command]
pub async fn settings_set_language(app: AppHandle, core: Core<'_>, language: String, resolved: String) -> AppResult<()> {
    if !valid_language(&language) {
        return Err(AppError::new(codes::INVALID_INPUT));
    }
    core.settings.update(|s| s.language = language)?;
    apply_language(&app, &core, &resolved);
    Ok(())
}

/// La UI comunica la lingua effettiva (anche «system» risolta): server e vassoio la seguono.
#[tauri::command]
pub async fn ui_language(app: AppHandle, core: Core<'_>, resolved: String) -> AppResult<()> {
    apply_language(&app, &core, &resolved);
    Ok(())
}

fn apply_language(app: &AppHandle, core: &AppCore, resolved: &str) {
    let lang = if resolved.starts_with("en") { "en" } else { "it" };
    core.api.set_language(lang);
    crate::tray::refresh(app, core);
}

#[tauri::command]
pub async fn settings_set_theme(core: Core<'_>, theme: String) -> AppResult<()> {
    if !valid_theme(&theme) {
        return Err(AppError::new(codes::INVALID_INPUT));
    }
    core.settings.update(|s| s.theme = theme)?;
    Ok(())
}

#[tauri::command]
pub async fn settings_set_autostart(app: AppHandle, enabled: bool) -> AppResult<bool> {
    let manager = app.autolaunch();
    if enabled { manager.enable() } else { manager.disable() }.map_err(autostart_err)?;
    manager.is_enabled().map_err(autostart_err)
}
