use crate::contract::Track;
use crate::error::Result;
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn local_add_folder(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    path: String,
) -> Result<Vec<Track>> {
    let state = state.inner().clone();
    tokio::task::spawn_blocking(move || crate::sources::local::add_folder(&app, &state, &path))
        .await
        .map_err(|error| crate::error::AppError::Message(error.to_string()))?
}
