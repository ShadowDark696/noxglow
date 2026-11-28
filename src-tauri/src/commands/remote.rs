use crate::contract::{IntegrationsReady, RemoteInfo};
use tauri::AppHandle;

#[tauri::command]
pub fn remote_info(app: AppHandle) -> RemoteInfo {
    crate::remote::info(&app)
}

#[tauri::command]
pub fn integrations_ready() -> IntegrationsReady {
    crate::integrations::ready()
}
