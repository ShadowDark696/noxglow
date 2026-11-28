use crate::contract::Playlist;
use crate::error::{AppError, Result};
use crate::playlists;
use crate::state::AppState;
use std::path::Path;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub async fn playlists_list(state: State<'_, Arc<AppState>>) -> Result<Vec<Playlist>> {
    playlists::list(state.inner())
}

#[tauri::command]
pub async fn playlist_save(
    state: State<'_, Arc<AppState>>,
    playlist: Playlist,
) -> Result<Vec<Playlist>> {
    playlists::save(state.inner(), &playlist)
}

#[tauri::command]
pub async fn playlist_delete(state: State<'_, Arc<AppState>>, id: String) -> Result<Vec<Playlist>> {
    playlists::delete(state.inner(), &id)
}

#[tauri::command]
pub async fn playlist_import(
    state: State<'_, Arc<AppState>>,
    url: String,
) -> Result<Vec<Playlist>> {
    playlists::import::import(state.inner(), &url).await
}

#[tauri::command]
pub async fn import_playlist(
    state: State<'_, Arc<AppState>>,
    path: String,
) -> Result<Vec<Playlist>> {
    playlists::m3u::import(state.inner(), &path)
}

#[tauri::command]
pub async fn export_playlist(
    state: State<'_, Arc<AppState>>,
    playlist_id: String,
    path: String,
    relative: Option<bool>,
) -> Result<usize> {
    let state = state.inner().clone();
    let playlist = playlists::list(&state)?
        .into_iter()
        .find(|playlist| playlist.id == playlist_id)
        .ok_or_else(|| AppError::InvalidInput(format!("unknown playlist: {playlist_id}")))?;
    tokio::task::spawn_blocking(move || {
        playlists::m3u::export(
            &playlist,
            Path::new(&path),
            relative.unwrap_or(true),
            |id| crate::sources::local::path_for(&state, id),
        )
    })
    .await
    .map_err(|error| AppError::Message(error.to_string()))?
}

#[tauri::command]
pub async fn playlists_web_sync(state: State<'_, Arc<AppState>>) -> Result<Vec<Playlist>> {
    crate::playlists::web::sync(&state).await
}
