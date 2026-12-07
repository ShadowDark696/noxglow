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
        lyrics = providers::fetch(state, &providers::as_song(track)).await;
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
        if translate::configured(&settings) && translate::valid_target(target) {
            value.lines =
                translate::translate_cached(app, &state.http, &settings, &value.lines, target)
                    .await;
        }
    }
    if state.is_current(generation) {
        deliver(app, state, track, value);
    }
}

pub fn prepared(state: &AppState, track: &Track, mut lyrics: Lyrics) -> Lyrics {
    let offset = cache::get_offset(
        state,
        &cache::key_for(&track.artist, &track.title, track.duration_ms),
    );
    if offset != 0 {
        cache::apply_offset(&mut lyrics, offset);
    }
    lyrics
}

pub fn deliver(app: &AppHandle, state: &AppState, track: &Track, lyrics: Lyrics) -> Lyrics {
    let lyrics = prepared(state, track, lyrics);
    events::emit(app, Event::Lyrics(Some(lyrics.clone())));
    lyrics
}

pub async fn search(state: &AppState, query: &str) -> Vec<Lyrics> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let track = state.now_playing().track;
    let (mut found, others) = tokio::join!(lrclib::search(&state.http, trimmed), async {
        match &track {
            Some(track) => providers::every(&state.http, &providers::as_song(track)).await,
            None => Vec::new(),
        }
    });
    found.splice(0..0, others);
    found
}
