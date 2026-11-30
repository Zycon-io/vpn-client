//! Comandi Tauri esposti alla UI. Ognuno ha il suo permesso `allow-<nome>`
//! (generato da `build.rs` con [`COMMANDS`]) e la capability `main` li elenca
//! uno per uno: niente plugin raggiungibili dalla UI oltre agli eventi.

pub mod app;
pub mod update;
pub mod auth;
pub mod data;
pub mod pages;
pub mod service;
pub mod settings;

#[cfg(test)]
/// Deve restare uguale all'elenco in `build.rs` (verificato da un test).
pub const COMMANDS: &[&str] = &[
    "session_restore", "auth_login", "auth_verify_otp", "auth_retry", "auth_cancel",
    "auth_providers", "auth_oauth", "auth_logout", "open_server_page",
    "projects_list", "connections_list", "connection_create",
    "device_status", "device_setup", "devices_list", "device_revoke", "device_import",
    "vpn_connect", "vpn_disconnect", "vpn_state",
    "settings_get", "settings_set_server", "settings_set_language", "ui_language",
    "settings_set_theme", "settings_set_autostart",
    "app_info", "diagnostics_report", "diagnostics_copy", "update_check", "update_install",
    "service_status", "service_install", "service_uninstall", "service_relaunch",
];

#[macro_export]
macro_rules! command_handler {
    () => {
        tauri::generate_handler![
            $crate::commands::auth::session_restore,
            $crate::commands::auth::auth_login,
            $crate::commands::auth::auth_verify_otp,
            $crate::commands::auth::auth_retry,
            $crate::commands::auth::auth_cancel,
            $crate::commands::auth::auth_providers,
            $crate::commands::auth::auth_oauth,
            $crate::commands::auth::auth_logout,
            $crate::commands::pages::open_server_page,
            $crate::commands::data::projects_list,
            $crate::commands::data::connections_list,
            $crate::commands::data::connection_create,
            $crate::commands::data::device_status,
            $crate::commands::data::device_setup,
            $crate::commands::data::devices_list,
            $crate::commands::data::device_revoke,
            $crate::commands::data::device_import,
            $crate::commands::data::vpn_connect,
            $crate::commands::data::vpn_disconnect,
            $crate::commands::data::vpn_state,
            $crate::commands::settings::settings_get,
            $crate::commands::settings::settings_set_server,
            $crate::commands::settings::settings_set_language,
            $crate::commands::settings::ui_language,
            $crate::commands::settings::settings_set_theme,
            $crate::commands::settings::settings_set_autostart,
            $crate::commands::app::app_info,
            $crate::commands::app::diagnostics_report,
            $crate::commands::app::diagnostics_copy,
            $crate::commands::update::update_check,
            $crate::commands::update::update_install,
            $crate::commands::service::service_status,
            $crate::commands::service::service_install,
            $crate::commands::service::service_uninstall,
            $crate::commands::service::service_relaunch,
        ]
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn elenco_uguale_a_build_rs_e_capability() {
        let build = include_str!("../../build.rs");
        let capability = include_str!("../../capabilities/main.json");
        for cmd in super::COMMANDS {
            assert!(build.contains(&format!("\"{cmd}\"")), "{cmd} manca in build.rs");
            let perm = format!("\"allow-{}\"", cmd.replace('_', "-"));
            assert!(capability.contains(&perm), "{perm} manca nella capability");
        }
    }
}
