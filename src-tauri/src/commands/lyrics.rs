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
    store(&app, state.inner(), lyrics)
}

fn store(app: &AppHandle, state: &AppState, lyrics: Lyrics) -> Result<()> {
    if let Some(track) = state.now_playing().track {
        let key = crate::lyrics::cache::key_for(&track.artist, &track.title, track.duration_ms);
        crate::lyrics::cache::put(state, &key, &lyrics)?;
        tracing::info!(title = %track.title, source = %lyrics.source, "lyrics replaced by hand");
    }
    crate::events::emit(app, crate::events::Event::Lyrics(Some(lyrics)));
    Ok(())
}

#[tauri::command]
pub async fn lyrics_sync(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    lyrics: Lyrics,
) -> Result<Lyrics> {
    let state = state.inner().clone();
    let timed = crate::lyrics::sync::run(&app, &state, &lyrics).await?;
    store(&app, &state, timed.clone())?;
    Ok(timed)
}

#[tauri::command]
pub async fn lyrics_sync_ready(app: AppHandle) -> bool {
    tokio::task::spawn_blocking(move || crate::lyrics::sync::ready(&app))
        .await
        .unwrap_or(false)
}

#[tauri::command]
pub fn lyrics_translate_ready() -> bool {
    crate::lyrics::translate::configured()
}
