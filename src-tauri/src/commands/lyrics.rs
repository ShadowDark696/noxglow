use crate::contract::Lyrics;
use crate::error::Result;
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn lyrics_search(state: State<'_, Arc<AppState>>, query: String) -> Result<Vec<Lyrics>> {
    Ok(crate::lyrics::search(state.inner(), &query).await)
}

#[tauri::command]
pub async fn lyrics_apply(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    lyrics: Lyrics,
) -> Result<()> {
    let state = state.inner().clone();
    if let Some(track) = state.now_playing().track {
        let key = crate::lyrics::cache::key_for(&track.artist, &track.title, track.duration_ms);
        crate::lyrics::cache::put(&state, &key, &lyrics)?;
        tracing::info!(title = %track.title, source = %lyrics.source, "lyrics replaced by hand");
    }
    crate::events::emit(&app, crate::events::Event::Lyrics(Some(lyrics)));
    Ok(())
}
