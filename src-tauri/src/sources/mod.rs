pub mod apple_video;
pub mod itunes_search;
pub mod library;
pub mod local;
pub mod local_player;
pub mod play;
pub mod soundcloud;
pub mod spotify;
pub mod spotify_auth;
pub mod youtube_video;
pub mod ytmusic;

use crate::contract::{Album, SearchResult, SourceId, Track};
use crate::error::Result;
use crate::state::AppState;

fn effective_source(state: &AppState, source: SourceId) -> SourceId {
    if source != SourceId::Auto {
        return source;
    }
    match state.now_playing().track.map(|track| track.source) {
        Some(SourceId::SpotifyWeb | SourceId::Amazon) => SourceId::Auto,
        Some(SourceId::Auto) | None => SourceId::Ytmusic,
        Some(playing) => playing,
    }
}

pub async fn search(state: &AppState, query: &str, source: SourceId) -> Result<SearchResult> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(SearchResult::default());
    }
    match effective_source(state, source) {
        SourceId::Apple | SourceId::Auto => itunes_search::search(&state.http, trimmed).await,
        SourceId::Spotify => spotify::search(state, trimmed).await,
        SourceId::Ytmusic => ytmusic::search(&state.http, trimmed).await,
        SourceId::Soundcloud => soundcloud::search(&state.http, trimmed).await,
        SourceId::Local => Ok(local::search(state, trimmed)),
        SourceId::SpotifyWeb | SourceId::Amazon => Err(crate::error::AppError::NotConfigured(
            "this source is driven by the browser extension".into(),
        )),
    }
}

pub async fn artist_albums(state: &AppState, track: &Track) -> Vec<Album> {
    let result = match track.source {
        SourceId::Apple | SourceId::Auto => {
            itunes_search::artist_albums(&state.http, &track.artist).await
        }
        SourceId::Spotify => spotify::artist_albums(state, &track.artist).await,
        SourceId::Local => Ok(local::artist_albums(state, track)),
        _ => Ok(Vec::new()),
    };
    let albums = result.unwrap_or_else(|error| {
        tracing::debug!(%error, "artist albums unavailable");
        Vec::new()
    });
    if !albums.is_empty() || track.source == SourceId::Local {
        return albums;
    }
    itunes_search::artist_albums(&state.http, apple_video::primary_artist(&track.artist))
        .await
        .unwrap_or_default()
}

pub async fn up_next(state: &AppState, track: &Track) -> Vec<Track> {
    let result = match track.source {
        SourceId::Apple | SourceId::Auto => itunes_search::up_next(&state.http, track).await,
        SourceId::Spotify => spotify::up_next(state, track).await,
        SourceId::Local => Ok(local::up_next(state, track)),
        SourceId::Ytmusic => ytmusic_related(state, track).await,
        _ => Ok(Vec::new()),
    };
    let queue = result.unwrap_or_else(|error| {
        tracing::debug!(%error, "queue unavailable");
        Vec::new()
    });
    if !queue.is_empty() || track.source == SourceId::Local {
        return queue;
    }
    let lead = Track {
        artist: apple_video::primary_artist(&track.artist).to_string(),
        ..track.clone()
    };
    itunes_search::up_next(&state.http, &lead)
        .await
        .unwrap_or_default()
}

pub fn open_external(url: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("cmd");
        command.args(["/C", "start", ""]).arg(url);
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = std::process::Command::new("open");
        command.arg(url);
        command
    };
    #[cfg(target_os = "linux")]
    let mut command = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(url);
        command
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| crate::error::AppError::Message(format!("cannot open {url}: {error}")))
}

fn bracket_text(title: &str) -> Option<&str> {
    let start = title.find(['(', '['])? + 1;
    let end = title[start..].find([')', ']'])? + start;
    let inner = title[start..end].trim();
    let inner = inner
        .strip_prefix("from ")
        .or_else(|| inner.strip_prefix("From "))
        .unwrap_or(inner);
    (inner.len() > 3).then_some(inner)
}

async fn ytmusic_related(state: &AppState, track: &Track) -> Result<Vec<Track>> {
    let term = bracket_text(&track.title)
        .unwrap_or_else(|| apple_video::primary_artist(&track.artist))
        .to_string();
    let found = ytmusic::search(&state.http, &term).await?;
    Ok(found
        .top
        .into_iter()
        .filter(|song| song.title != track.title)
        .take(12)
        .collect())
}

pub async fn ytmusic_video_id(state: &AppState, track: &Track) -> Option<String> {
    let term = format!(
        "{} {}",
        apple_video::primary_artist(&track.artist),
        track.title
    );
    let found = ytmusic::search(&state.http, &term).await.ok()?;
    found
        .top
        .into_iter()
        .find(|song| song.title == track.title)
        .and_then(|song| song.id.strip_prefix("ytmusic:").map(str::to_string))
}
