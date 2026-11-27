use crate::contract::RemoteInfo;
use tauri::AppHandle;

#[tauri::command]
pub fn remote_info(app: AppHandle) -> RemoteInfo {
    crate::remote::info(&app)
}

#[tauri::command]
pub fn translate_ready() -> bool {
    crate::lyrics::translate::configured()
}
