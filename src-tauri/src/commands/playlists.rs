use crate::contract::Playlist;
use crate::error::Result;
use crate::playlists;
use crate::state::AppState;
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
pub async fn playlists_web_sync(state: State<'_, Arc<AppState>>) -> Result<Vec<Playlist>> {
    crate::playlists::web::sync(&state).await
}
