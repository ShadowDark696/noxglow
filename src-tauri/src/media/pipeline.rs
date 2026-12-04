use crate::art::{cache, palette};
use crate::contract::{NowPlaying, SourceId, Track};
use crate::events::{self, Event};
use crate::state::AppState;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use tokio_util::sync::CancellationToken;

pub fn spawn(
    app: AppHandle,
    track: Track,
    artwork: Option<Vec<u8>>,
    generation: u64,
    token: CancellationToken,
) {
    tokio::spawn(async move {
        let state = app.state::<Arc<AppState>>().inner().clone();
        if let Err(error) = crate::playlists::history::record(&state, &track) {
            tracing::warn!(%error, "history write failed");
        }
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
        cache::prune(&state.cache_dir, crate::storage::ARTWORK_BUDGET);
    });
}

async fn resolve_artwork_bytes(
    state: &AppState,
    track: &Track,
    artwork: Option<Vec<u8>>,
) -> Option<Vec<u8>> {
    let prefetched = cache::prefetch_path(&state.cache_dir, &track.id);
    if let Ok(bytes) = std::fs::read(&prefetched) {
        let _ = std::fs::remove_file(&prefetched);
        tracing::info!(size = bytes.len(), "artwork from prefetch");
        return Some(bytes);
    }
    let from_browser = track.source == SourceId::Ytmusic;
    if from_browser {
        if let Some(url) = crate::sources::apple_video::artwork(&state.http, track).await {
            if let Ok(bytes) = crate::art::download(&state.http, &url).await {
                tracing::info!(url, "artwork from apple catalog");
                return Some(bytes);
            }
        }
    }
    let artwork = match artwork {
        Some(bytes) if from_video_site(track) && is_tiny(&bytes) => {
            match sharper_thumbnail(state, track).await {
                Some(sharp) => {
                    tracing::info!(
                        size = sharp.len(),
                        "artwork upgraded from a tiny media session thumbnail"
                    );
                    return Some(sharp);
                }
                None => Some(bytes),
            }
        }
        other => other,
    };
    if let Some(bytes) = artwork.filter(|bytes| !(from_browser && is_square(bytes))) {
        tracing::info!(size = bytes.len(), "artwork from media session");
        return Some(bytes);
    }
    let url = match track.artwork_url.clone() {
        Some(url) => url,
        None => {
            let guessed = if from_browser {
                ytmusic_artwork(&state.http, track).await
            } else {
                crate::sources::itunes_search::artwork_url(&state.http, track).await
            };
            match guessed {
                Some(url) => url,
                None => youtube_thumbnail(&state.http, track).await?,
            }
        }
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

const TINY_SIDE: u32 = 480;

fn from_video_site(track: &Track) -> bool {
    !matches!(
        track.source,
        SourceId::Spotify
            | SourceId::Apple
            | SourceId::Local
            | SourceId::Amazon
            | SourceId::Soundcloud
    )
}

fn is_tiny(bytes: &[u8]) -> bool {
    image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()
        .and_then(|reader| reader.into_dimensions().ok())
        .is_some_and(|(width, height)| width.max(height) < TINY_SIDE)
}

async fn sharper_thumbnail(state: &AppState, track: &Track) -> Option<Vec<u8>> {
    let id = crate::sources::youtube_video::search_id(&state.http, track).await?;
    for name in ["maxresdefault", "sddefault", "hqdefault"] {
        let url = format!("https://i.ytimg.com/vi/{id}/{name}.jpg");
        if let Ok(bytes) = crate::art::download(&state.http, &url).await {
            if !is_tiny(&bytes) || name == "hqdefault" {
                return Some(bytes);
            }
        }
    }
    None
}

fn is_square(bytes: &[u8]) -> bool {
    image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()
        .and_then(|reader| reader.into_dimensions().ok())
        .is_some_and(|(width, height)| width == height)
}

async fn ytmusic_artwork(client: &reqwest::Client, track: &Track) -> Option<String> {
    let term = format!(
        "{} {}",
        crate::sources::apple_video::primary_artist(&track.artist),
        track.title
    );
    let found = crate::sources::ytmusic::search(client, &term).await.ok()?;
    found.top.into_iter().find_map(|song| song.artwork_url)
}

async fn youtube_thumbnail(client: &reqwest::Client, track: &Track) -> Option<String> {
    let id = crate::sources::youtube_video::search_id(client, track).await?;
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
    let key = cache::cache_key(&format!("{}|{}", track.id, bytes.len()));
    let path = cache::store(&state.cache_dir, &key, &bytes).ok()?;
    if !state.is_current(generation) {
        return Some(path);
    }
    if let Some(url) = cache::asset_url(&path) {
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
    if crate::state::now_ms()
        < state
            .queue_hold_until
            .load(std::sync::atomic::Ordering::SeqCst)
    {
        return;
    }
    let queue = crate::sources::up_next(state, track).await;
    if state.is_current(generation) {
        crate::commands::queue::publish(app, state, queue);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(source: SourceId) -> Track {
        Track {
            id: "song".into(),
            source,
            title: "Cancion".into(),
            artist: "Artista".into(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        }
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let image = image::RgbaImage::from_pixel(width, height, image::Rgba([20, 40, 60, 255]));
        let mut bytes = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut bytes, image::ImageFormat::Png)
            .expect("png");
        bytes.into_inner()
    }

    #[test]
    fn only_video_sites_get_a_sharper_thumbnail() {
        assert!(from_video_site(&track(SourceId::Ytmusic)));
        assert!(from_video_site(&track(SourceId::Auto)));
        for source in [
            SourceId::Spotify,
            SourceId::Apple,
            SourceId::Local,
            SourceId::Amazon,
            SourceId::Soundcloud,
        ] {
            assert!(!from_video_site(&track(source)));
        }
    }

    #[test]
    fn small_artwork_counts_as_tiny() {
        assert!(is_tiny(&png(300, 300)));
        assert!(is_tiny(&png(200, 479)));
        assert!(!is_tiny(&png(600, 600)));
        assert!(!is_tiny(b"not an image"));
        assert!(!is_tiny(b""));
    }

    #[test]
    fn square_artwork_is_recognised() {
        assert!(is_square(&png(600, 600)));
        assert!(!is_square(&png(600, 599)));
        assert!(!is_square(b""));
    }
}
