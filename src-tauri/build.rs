//! Permessi `allow-<comando>` per ogni comando dell'app (vedi `src/commands/mod.rs`).

const COMMANDS: &[&str] = &[
    "session_restore", "auth_login", "auth_verify_otp", "auth_retry", "auth_cancel",
    "auth_providers", "auth_oauth", "auth_logout", "open_server_page", "projects_list",
    "connections_list", "connection_create", "device_status", "device_setup", "devices_list",
    "device_revoke", "device_import", "vpn_connect", "vpn_disconnect", "vpn_state",
    "settings_get", "settings_set_server", "settings_set_language", "ui_language",
    "settings_set_theme", "settings_set_autostart", "app_info", "diagnostics_report",
    "diagnostics_copy", "update_check", "update_install", "service_status", "service_install",
    "service_uninstall", "service_relaunch",
];

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("tauri-build");
}
