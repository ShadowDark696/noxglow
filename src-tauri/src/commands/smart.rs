use crate::contract::{SmartList, Track};
use crate::error::Result;
use crate::playlists::smart;
use crate::state::AppState;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub async fn smart_lists(state: State<'_, Arc<AppState>>) -> Result<Vec<SmartList>> {
    smart::list(state.inner())
}

#[tauri::command]
pub async fn smart_list_save(
    state: State<'_, Arc<AppState>>,
    list: SmartList,
) -> Result<Vec<SmartList>> {
    smart::save(state.inner(), &list)
}

#[tauri::command]
pub async fn smart_list_delete(
    state: State<'_, Arc<AppState>>,
    id: String,
) -> Result<Vec<SmartList>> {
    smart::delete(state.inner(), &id)
}

#[tauri::command]
pub async fn smart_list_tracks(state: State<'_, Arc<AppState>>, id: String) -> Result<Vec<Track>> {
    smart::tracks(state.inner(), &id)
}
