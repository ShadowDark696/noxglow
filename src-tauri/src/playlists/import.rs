use crate::art::cache;
use crate::contract::{Playlist, SourceId, Track};
use crate::error::{AppError, Result};
use crate::sources::spotify;
use crate::state::AppState;
use lofty::prelude::*;
use std::path::{Path, PathBuf};

pub async fn import(state: &AppState, url: &str) -> Result<Vec<Playlist>> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput("empty import url".into()));
    }
    if trimmed.starts_with("http") && trimmed.contains("spotify.com") {
        return import_spotify(state, trimmed).await;
    }
    if trimmed.starts_with("http")
        && (trimmed.contains("youtube.com") || trimmed.contains("youtu.be"))
    {
        return import_youtube(state, trimmed).await;
    }
    let path = PathBuf::from(trimmed);
    if path.is_file() {
        return import_file(state, &path);
    }
    Err(AppError::InvalidInput("unsupported playlist source".into()))
}

async fn import_spotify(state: &AppState, url: &str) -> Result<Vec<Playlist>> {
    let id = url
        .split("/playlist/")
        .nth(1)
        .and_then(|rest| rest.split('?').next())
        .ok_or_else(|| AppError::InvalidInput("missing spotify playlist id".into()))?;
    let tracks = spotify::playlist_tracks(state, id).await?;
    if tracks.is_empty() {
        return Err(AppError::Message(
            "spotify playlist is empty or private".into(),
        ));
    }
    let playlist = Playlist {
        id: format!("import:spotify:{id}"),
        name: format!("Spotify playlist {id}"),
        cover_url: tracks.first().and_then(|track| track.artwork_url.clone()),
        tracks,
    };
    crate::playlists::save(state, &playlist)
}

async fn import_youtube(state: &AppState, url: &str) -> Result<Vec<Playlist>> {
    let list = url
        .split("list=")
        .nth(1)
        .and_then(|rest| rest.split('&').next())
        .ok_or_else(|| AppError::InvalidInput("missing youtube playlist id".into()))?;
    let items = crate::sources::ytmusic::playlist(&state.http, list).await?;
    if items.is_empty() {
        return Err(AppError::Message(
            "youtube playlist could not be read".into(),
        ));
    }
    let playlist = Playlist {
        id: format!("import:youtube:{list}"),
        name: format!("YouTube playlist {list}"),
        cover_url: items.first().and_then(|track| track.artwork_url.clone()),
        tracks: items,
    };
    crate::playlists::save(state, &playlist)
}

fn import_file(state: &AppState, path: &Path) -> Result<Vec<Playlist>> {
    let raw = std::fs::read_to_string(path)?;
    if path.extension().and_then(|value| value.to_str()) == Some("json") {
        let playlist: Playlist = serde_json::from_str(&raw)?;
        return crate::playlists::save(state, &playlist);
    }
    let tracks = parse_m3u(&raw, path.parent().unwrap_or_else(|| Path::new(".")));
    if tracks.is_empty() {
        return Err(AppError::Message("playlist has no readable entries".into()));
    }
    let playlist = Playlist {
        id: format!("import:m3u:{}", cache::cache_key(&path.to_string_lossy())),
        name: path
            .file_stem()
            .map(|value| value.to_string_lossy().to_string())
            .unwrap_or_else(|| "Imported playlist".into()),
        cover_url: None,
        tracks,
    };
    crate::playlists::save(state, &playlist)
}

fn parse_m3u(raw: &str, base: &Path) -> Vec<Track> {
    let mut tracks = Vec::new();
    for line in raw.lines() {
        let value = line.trim();
        if value.is_empty() || value.starts_with('#') {
            continue;
        }
        if let Some(track) = entry_track(value, base) {
            tracks.push(track);
        }
    }
    tracks
}

fn entry_track(value: &str, base: &Path) -> Option<Track> {
    if value.starts_with("http") {
        let source = if value.contains("spotify.com") {
            SourceId::Spotify
        } else if value.contains("soundcloud.com") {
            SourceId::Soundcloud
        } else if value.contains("youtube.com") || value.contains("youtu.be") {
            SourceId::Ytmusic
        } else {
            return None;
        };
        let id = value.rsplit('/').next().unwrap_or(value);
        return Some(Track {
            id: format!("{}:{}", source.as_str(), id.split('?').next().unwrap_or(id)),
            source,
            title: value.to_string(),
            artist: String::new(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        });
    }
    let path = if Path::new(value).is_absolute() {
        PathBuf::from(value)
    } else {
        base.join(value)
    };
    let tagged = lofty::read_from_path(&path).ok();
    let tag = tagged
        .as_ref()
        .and_then(|file| lofty::prelude::TaggedFileExt::primary_tag(file));
    let title = tag
        .and_then(|value| value.title())
        .map(|value| value.to_string())
        .unwrap_or_else(|| {
            path.file_stem()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_default()
        });
    let artist = tag
        .and_then(|value| value.artist())
        .map(|value| value.to_string())
        .unwrap_or_default();
    Some(Track {
        id: format!("local:{}", cache::cache_key(&path.to_string_lossy())),
        source: SourceId::Local,
        title,
        artist,
        album: String::new(),
        artwork_url: None,
        duration_ms: 0,
        explicit: false,
    })
}
