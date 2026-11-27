use crate::error::Result;
use tauri::AppHandle;

#[tauri::command]
pub async fn curtain_toggle(app: AppHandle) -> Result<bool> {
    crate::windows::curtain::toggle(&app)
}
