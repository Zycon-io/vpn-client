//! Progetti, connessioni, dispositivo e tunnel.

use std::sync::Arc;

use tauri::State;
use zeroize::Zeroizing;

use crate::api::types::{VpnConnection, VpnProject};
use crate::core::AppCore;
use crate::device::{DeviceStatus, DeviceView};
use crate::error::AppResult;
use crate::projects::ConnectionsPage;
use crate::settings::DeviceRecord;
use crate::tunnel::VpnSnapshot;

type Core<'a> = State<'a, Arc<AppCore>>;

#[tauri::command]
pub async fn projects_list(core: Core<'_>) -> AppResult<Vec<VpnProject>> {
    core.projects().await
}

#[tauri::command]
pub async fn connections_list(core: Core<'_>, project_id: u64) -> AppResult<ConnectionsPage> {
    core.connections(project_id).await
}

#[tauri::command]
pub async fn connection_create(core: Core<'_>, project_id: u64, name: String) -> AppResult<VpnConnection> {
    core.create_connection(project_id, &name).await
}

#[tauri::command]
pub async fn device_status(core: Core<'_>) -> AppResult<DeviceStatus> {
    let account = core.account().await?;
    core.devices.status(&account).await
}

#[tauri::command]
pub async fn device_setup(core: Core<'_>, name: String) -> AppResult<DeviceRecord> {
    let account = core.account().await?;
    let device = core.devices.setup(&account, &name).await?;
    core.diag.log(format!("dispositivo registrato (chiave {})", device.user_key_id));
    Ok(device)
}

#[tauri::command]
pub async fn devices_list(core: Core<'_>) -> AppResult<Vec<DeviceView>> {
    let account = core.account().await?;
    core.devices.list(&account).await
}

#[tauri::command]
pub async fn device_revoke(core: Core<'_>, key_id: u64) -> AppResult<()> {
    let account = core.account().await?;
    core.devices.revoke(&account, key_id).await?;
    core.diag.log(format!("dispositivo revocato (chiave {key_id})"));
    Ok(())
}

/// L'unico punto in cui una privata passa dalla UI: va subito al servizio.
#[tauri::command]
pub async fn device_import(core: Core<'_>, private_key: String) -> AppResult<DeviceRecord> {
    let account = core.account().await?;
    core.devices.import(&account, Zeroizing::new(private_key)).await
}

#[tauri::command]
pub async fn vpn_connect(core: Core<'_>, project_id: u64, connection_id: u64) -> AppResult<()> {
    core.connect(project_id, connection_id).await
}

#[tauri::command]
pub async fn vpn_disconnect(core: Core<'_>) -> AppResult<()> {
    core.disconnect().await
}

#[tauri::command]
pub async fn vpn_state(core: Core<'_>) -> AppResult<VpnSnapshot> {
    core.refresh_status().await;
    Ok(core.tracker.snapshot())
}
