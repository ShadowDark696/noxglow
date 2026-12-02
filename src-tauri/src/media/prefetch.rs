use crate::contract::{NowPlaying, Track};
use crate::state::AppState;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

const THRESHOLD: f64 = 0.8;

pub fn maybe(app: &AppHandle, playing: &NowPlaying) {
    if !playing.is_playing {
        return;
    }
    let Some(track) = playing.track.as_ref() else {
        return;
    };
    if !should_prefetch(playing.position_ms, track.duration_ms) {
        return;
    }
    let state = app.state::<Arc<AppState>>().inner().clone();
    let Some(next) = state.queue.lock().ok().and_then(|queue| queue.peek_next()) else {
        return;
    };
    if next.id == track.id || !claim(&state, &next.id) {
        return;
    }
    tokio::spawn(async move {
        warm_lyrics(&state, &next).await;
        warm_artwork(&state, &next).await;
    });
}

fn should_prefetch(position_ms: u64, duration_ms: u64) -> bool {
    duration_ms > 0 && (position_ms as f64) >= THRESHOLD * (duration_ms as f64)
}

fn claim(state: &AppState, track_id: &str) -> bool {
    let Ok(mut slot) = state.prefetched.lock() else {
        return false;
    };
    if slot.as_deref() == Some(track_id) {
        return false;
    }
    *slot = Some(track_id.to_string());
    true
}

async fn warm_lyrics(state: &AppState, track: &Track) {
    if !state.settings().lyrics.enabled {
        return;
    }
    let key = crate::lyrics::cache::key_for(&track.artist, &track.title, track.duration_ms);
    if crate::lyrics::cache::get(state, &key).is_some() {
        return;
    }
    let Some(lyrics) = crate::lyrics::providers::fetch(state, track).await else {
        return;
    };
    if let Err(error) = crate::lyrics::cache::put(state, &key, &lyrics) {
        tracing::warn!(%error, "prefetch lyrics cache write failed");
    }
}

async fn warm_artwork(state: &AppState, track: &Track) {
    let path = crate::art::cache::prefetch_path(&state.cache_dir, &track.id);
    if path.exists() {
        return;
    }
    let Some(url) = track.artwork_url.as_deref() else {
        return;
    };
    if url.starts_with("asset:") || url.starts_with("http://asset.") {
        return;
    }
    match crate::art::download(&state.http, url).await {
        Ok(bytes) => {
            if let Err(error) =
                crate::art::cache::store_prefetched(&state.cache_dir, &track.id, &bytes)
            {
                tracing::warn!(%error, "prefetch artwork write failed");
            }
        }
        Err(error) => tracing::debug!(%error, "prefetch artwork failed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_last_fifth_is_prefetched() {
        assert!(!should_prefetch(0, 100_000));
        assert!(!should_prefetch(79_999, 100_000));
        assert!(should_prefetch(80_000, 100_000));
        assert!(should_prefetch(150_000, 100_000));
        assert!(!should_prefetch(50_000, 0));
    }
}
