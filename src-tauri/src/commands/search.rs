use crate::contract::{SearchResult, SourceId, Track};
use crate::error::Result;
use crate::sources;
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn search(
    state: State<'_, Arc<AppState>>,
    query: String,
    source: SourceId,
) -> Result<SearchResult> {
    sources::search(state.inner(), &query, source).await
}

#[tauri::command]
pub async fn play_track(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    track: Track,
) -> Result<()> {
    let state = state.inner().clone();
    sources::play::play(&app, &state, &track)
}

#[tauri::command]
pub async fn play_album(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    album_id: String,
    source: SourceId,
) -> Result<()> {
    sources::play::play_album(&app, state.inner(), &album_id, source)
}
