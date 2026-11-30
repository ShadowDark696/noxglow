use crate::contract::{GuestLink, GuestRequest};
use crate::error::Result;
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn guest_link_start(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<GuestLink> {
    let state = state.inner().clone();
    crate::guests::tunnel::start(&app, &state).await
}

#[tauri::command]
pub async fn guest_link_stop(app: AppHandle) -> Result<GuestLink> {
    Ok(crate::guests::tunnel::stop(&app).await)
}

#[tauri::command]
pub fn guest_link_status() -> GuestLink {
    crate::guests::tunnel::status()
}

#[tauri::command]
pub fn guest_requests() -> Vec<GuestRequest> {
    crate::guests::pending()
}

#[tauri::command]
pub async fn guest_resolve(app: AppHandle, id: String, accept: bool) -> Result<Vec<GuestRequest>> {
    crate::guests::resolve(&app, &id, accept).await
}
