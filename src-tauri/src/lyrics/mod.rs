pub mod cache;
mod lrc;
pub mod lrclib;
pub mod providers;
pub mod sync;
pub mod translate;
pub mod words;

use crate::contract::{Lyrics, Track};
use crate::events::{self, Event};
use crate::state::AppState;
use tauri::AppHandle;

pub async fn publish(app: &AppHandle, state: &AppState, track: &Track, generation: u64) {
    let settings = state.settings();
    if !settings.lyrics.enabled {
        if state.is_current(generation) {
            events::emit(app, Event::Lyrics(None));
        }
        return;
    }
    let key = cache::key_for(&track.artist, &track.title, track.duration_ms);
    let mut lyrics = cache::get(state, &key);
    if lyrics.is_none() {
        lyrics = providers::fetch(state, track).await;
        if let Some(value) = lyrics.as_ref() {
            if let Err(error) = cache::put(state, &key, value) {
                tracing::warn!(%error, "lyrics cache write failed");
            }
        }
    }
    let Some(mut value) = lyrics else {
        if state.is_current(generation) {
            events::emit(app, Event::Lyrics(None));
        }
        return;
    };
    if let Some(target) = settings.lyrics.translate.as_deref() {
        match translate::provider() {
            Ok(provider) => {
                match translate::translate_lines(
                    &state.http,
                    provider.as_ref(),
                    &value.lines,
                    target,
                )
                .await
                {
                    Ok(lines) => value.lines = lines,
                    Err(error) => tracing::warn!(%error, "lyrics translation failed"),
                }
            }
            Err(error) => tracing::debug!(%error, "no translation provider"),
        }
    }
    if state.is_current(generation) {
        events::emit(app, Event::Lyrics(Some(value)));
    }
}

pub async fn search(state: &AppState, query: &str) -> Vec<Lyrics> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    lrclib::search(&state.http, trimmed).await
}
