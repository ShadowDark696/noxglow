use crate::art::cache;
use crate::contract::{Album, AlbumKind, SearchResult, SourceId, Track};
use crate::error::{AppError, Result};
use crate::state::{now_ms, AppState};
use lofty::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const AUDIO_EXTENSIONS: [&str; 9] = [
    "mp3", "flac", "m4a", "aac", "ogg", "opus", "wav", "wma", "aiff",
];
const MAX_FILES: usize = 8000;
const MAX_DEPTH: usize = 8;

pub fn folder(root: &str) -> Result<PathBuf> {
    let path = PathBuf::from(root);
    if !path.is_dir() {
        return Err(AppError::InvalidInput(format!("not a folder: {root}")));
    }
    Ok(path)
}

pub fn add_folder(state: &AppState, root: &str) -> Result<Vec<Track>> {
    let path = folder(root)?;
    let mut files = Vec::new();
    collect(&path, 0, &mut files);
    let mut tracks = Vec::new();
    let connection = state.db()?;
    for file in files.into_iter().take(MAX_FILES) {
        if let Some(track) = read_track(state, &file) {
            let payload = serde_json::to_string(&track)?;
            connection.execute(
                "INSERT INTO local_tracks (id, path, payload, added_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET path = excluded.path, payload = excluded.payload",
                rusqlite::params![
                    track.id.clone(),
                    file.to_string_lossy().to_string(),
                    payload,
                    now_ms()
                ],
            )?;
            tracks.push(track);
        }
    }
    tracing::info!(count = tracks.len(), "local folder indexed");
    Ok(tracks)
}

pub fn collect(directory: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH || out.len() >= MAX_FILES {
        return;
    }
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            collect(&path, depth + 1, out);
            continue;
        }
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.to_ascii_lowercase())
            .unwrap_or_default();
        if AUDIO_EXTENSIONS.contains(&extension.as_str()) {
            out.push(path);
        }
    }
}

pub fn read_track(state: &AppState, path: &Path) -> Option<Track> {
    let tagged = lofty::read_from_path(path).ok()?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());
    let duration_ms = tagged.properties().duration().as_millis() as u64;
    let fallback_title = path
        .file_stem()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_default();
    let title = tag
        .and_then(|value| value.title())
        .map(|value| value.to_string())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(fallback_title);
    let artist = tag
        .and_then(|value| value.artist())
        .map(|value| value.to_string())
        .unwrap_or_else(|| "Unknown artist".into());
    let album = tag
        .and_then(|value| value.album())
        .map(|value| value.to_string())
        .unwrap_or_else(|| "Unknown album".into());
    let artwork_url = tag
        .and_then(|value| value.pictures().first())
        .and_then(|picture| {
            cache::store(
                &state.cache_dir,
                &cache::cache_key(&path.to_string_lossy()),
                picture.data(),
            )
            .ok()
        })
        .and_then(|file| cache::asset_url(&file));
    Some(Track {
        id: format!("local:{}", cache::cache_key(&path.to_string_lossy())),
        source: SourceId::Local,
        title,
        artist,
        album,
        artwork_url,
        duration_ms,
        explicit: false,
    })
}

pub fn search(state: &AppState, query: &str) -> SearchResult {
    let needle = query.to_ascii_lowercase();
    let tracks: Vec<Track> = all_tracks(state)
        .into_iter()
        .filter(|track| {
            track.title.to_ascii_lowercase().contains(&needle)
                || track.artist.to_ascii_lowercase().contains(&needle)
                || track.album.to_ascii_lowercase().contains(&needle)
        })
        .take(40)
        .collect();
    SearchResult {
        top: tracks,
        artists: Vec::new(),
        albums: Vec::new(),
    }
}

pub fn all_tracks(state: &AppState) -> Vec<Track> {
    let Ok(connection) = state.db() else {
        return Vec::new();
    };
    let Ok(mut statement) =
        connection.prepare("SELECT payload FROM local_tracks ORDER BY rowid DESC")
    else {
        return Vec::new();
    };
    let rows = statement.query_map([], |row| row.get::<_, String>(0));
    let Ok(rows) = rows else {
        return Vec::new();
    };
    rows.flatten()
        .filter_map(|payload| serde_json::from_str::<Track>(&payload).ok())
        .collect()
}

pub fn artist_albums(state: &AppState, track: &Track) -> Vec<Album> {
    let mut seen = HashSet::new();
    all_tracks(state)
        .into_iter()
        .filter(|candidate| candidate.artist.eq_ignore_ascii_case(&track.artist))
        .filter_map(|candidate| {
            if !seen.insert(candidate.album.clone()) {
                return None;
            }
            Some(Album {
                id: format!("local:album:{}", cache::cache_key(&candidate.album)),
                title: candidate.album,
                year: None,
                kind: AlbumKind::Album,
                artwork_url: candidate.artwork_url.unwrap_or_default(),
            })
        })
        .take(24)
        .collect()
}

pub fn up_next(state: &AppState, track: &Track) -> Vec<Track> {
    all_tracks(state)
        .into_iter()
        .filter(|candidate| candidate.id != track.id)
        .take(12)
        .collect()
}

pub fn is_indexed(state: &AppState, path: &Path) -> bool {
    let Ok(connection) = state.db() else {
        return false;
    };
    let Ok(mut statement) = connection.prepare("SELECT path FROM local_tracks") else {
        return false;
    };
    let Ok(rows) = statement.query_map([], |row| row.get::<_, String>(0)) else {
        return false;
    };
    let stored: Vec<String> = rows.flatten().collect();
    let wanted = path.to_string_lossy().to_lowercase();
    stored
        .iter()
        .any(|entry| Path::new(entry) == path || entry.to_lowercase() == wanted)
}

pub fn path_for(state: &AppState, track_id: &str) -> Option<PathBuf> {
    let connection = state.db().ok()?;
    let mut statement = connection
        .prepare("SELECT path FROM local_tracks WHERE id = ?1")
        .ok()?;
    let path: String = statement.query_row([track_id], |row| row.get(0)).ok()?;
    Some(PathBuf::from(path))
}
