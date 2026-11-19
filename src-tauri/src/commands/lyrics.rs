use crate::contract::Lyrics;
use crate::error::Result;
use crate::state::AppState;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub async fn lyrics_search(state: State<'_, Arc<AppState>>, query: String) -> Result<Vec<Lyrics>> {
    Ok(crate::lyrics::search(state.inner(), &query).await)
}
