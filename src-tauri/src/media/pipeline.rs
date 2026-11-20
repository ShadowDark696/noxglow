use crate::art::{cache, palette};
use crate::contract::{NowPlaying, Track};
use crate::events::{self, Event};
use crate::state::AppState;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tokio_util::sync::CancellationToken;

const ARTWORK_BUDGET_BYTES: u64 = 200 * 1024 * 1024;

pub fn spawn(
    app: AppHandle,
    track: Track,
    artwork: Option<Vec<u8>>,
    generation: u64,
    token: CancellationToken,
) {
    tokio::spawn(async move {
        let state = app.state::<Arc<AppState>>().inner().clone();
        let bytes = resolve_artwork_bytes(&state, &track, artwork).await;
        apply_artwork(&app, &state, &track, bytes.clone(), generation);
        let work = async {
            tokio::join!(
                extract_palette(&app, &state, bytes, generation),
                crate::lyrics::publish(&app, &state, &track, generation),
                publish_albums(&app, &state, &track, generation),
                publish_queue(&app, &state, &track, generation),
                crate::wallpaper::publish(&app, &state, &track, generation),
            )
        };
        tokio::select! {
            _ = token.cancelled() => {}
            _ = work => {}
        }
        cache::prune(&state.cache_dir, ARTWORK_BUDGET_BYTES);
    });
}

async fn resolve_artwork_bytes(
    state: &AppState,
    track: &Track,
    artwork: Option<Vec<u8>>,
) -> Option<Vec<u8>> {
    if let Some(bytes) = artwork {
        tracing::info!(size = bytes.len(), "artwork from media session");
        return Some(bytes);
    }
    let url = match track.artwork_url.clone() {
        Some(url) => url,
        None => match crate::sources::itunes_search::artwork_url(&state.http, track).await {
            Some(url) => url,
            None => youtube_thumbnail(&state.http, track).await?,
        },
    };
    let url = &url;
    tracing::info!(url, "artwork url resolved");
    if url.starts_with("asset:") || url.starts_with("http://asset.") {
        return None;
    }
    match crate::art::download(&state.http, url).await {
        Ok(bytes) => Some(bytes),
        Err(error) => {
            tracing::warn!(%error, "artwork download failed");
            None
        }
    }
}

async fn youtube_thumbnail(client: &reqwest::Client, track: &Track) -> Option<String> {
    let term = format!("{} {}", track.artist, track.title);
    let response = client
        .get("https://www.youtube.com/results")
        .query(&[("search_query", term.trim()), ("sp", "EgIQAQ==")])
        .header("User-Agent", "Mozilla/5.0")
        .header("Accept-Language", "en-US,en;q=0.9")
        .header("Cookie", "CONSENT=YES+1")
        .send()
        .await
        .map_err(|error| tracing::warn!(%error, "youtube search failed"))
        .ok()?;
    let status = response.status();
    let page = response
        .text()
        .await
        .map_err(|error| tracing::warn!(%error, "youtube body failed"))
        .ok()?;
    let marker = "\"videoId\":\"";
    let Some(position) = page.find(marker) else {
        tracing::warn!(%status, length = page.len(), "youtube search had no video id");
        return None;
    };
    let start = position + marker.len();
    let id = page.get(start..start + 11)?;
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    tracing::info!(id, "youtube thumbnail found");
    Some(format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"))
}

fn apply_artwork(
    app: &AppHandle,
    state: &AppState,
    track: &Track,
    bytes: Option<Vec<u8>>,
    generation: u64,
) -> Option<PathBuf> {
    let bytes = bytes?;
    let path = cache::store(&state.cache_dir, &cache::cache_key(&track.id), &bytes).ok()?;
    if !state.is_current(generation) {
        return Some(path);
    }
    if let Some(url) = cache::asset_url(app, &path) {
        if let Ok(mut current) = state.now_playing.write() {
            if let Some(active) = current.track.as_mut() {
                active.artwork_url = Some(url);
            }
        }
        let updated: NowPlaying = state.now_playing();
        events::emit(app, Event::NowPlaying(updated));
    }
    Some(path)
}

async fn extract_palette(
    app: &AppHandle,
    state: &AppState,
    bytes: Option<Vec<u8>>,
    generation: u64,
) {
    let Some(bytes) = bytes else {
        return;
    };
    let result = tokio::task::spawn_blocking(move || palette::extract(&bytes)).await;
    let Ok(Ok(value)) = result else {
        tracing::warn!("palette extraction failed");
        return;
    };
    if !state.is_current(generation) {
        return;
    }
    if let Ok(mut slot) = state.palette.write() {
        *slot = Some(value.clone());
    }
    events::emit(app, Event::Palette(value));
}

async fn publish_albums(app: &AppHandle, state: &AppState, track: &Track, generation: u64) {
    let albums = crate::sources::artist_albums(state, track).await;
    if state.is_current(generation) {
        events::emit(app, Event::ArtistAlbums(albums));
    }
}

async fn publish_queue(app: &AppHandle, state: &AppState, track: &Track, generation: u64) {
    let queue = crate::sources::up_next(state, track).await;
    if state.is_current(generation) {
        events::emit(app, Event::UpNext(queue));
    }
}
