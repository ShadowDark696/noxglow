use crate::art::cache;
use crate::contract::{Album, AlbumKind, SearchResult, SourceId, Track};
use crate::error::{AppError, Result};
use crate::state::AppState;
use lofty::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const AUDIO_EXTENSIONS: [&str; 8] = ["mp3", "flac", "m4a", "aac", "ogg", "wav", "aiff", "aif"];
const OPENED_LIMIT: usize = 64;

static OPENED: Mutex<Vec<(String, PathBuf)>> = Mutex::new(Vec::new());
const MAX_FILES: usize = 200_000;
const MAX_DEPTH: usize = 16;

pub fn folder(root: &str) -> Result<PathBuf> {
    let path = PathBuf::from(root);
    if !path.is_dir() {
        return Err(AppError::InvalidInput(format!("not a folder: {root}")));
    }
    Ok(path)
}

pub fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| AUDIO_EXTENSIONS.contains(&value.to_ascii_lowercase().as_str()))
}

pub fn remember_opened(track_id: &str, path: &Path) {
    let Ok(mut opened) = OPENED.lock() else {
        return;
    };
    opened.retain(|(id, _)| id != track_id);
    opened.push((track_id.to_string(), path.to_path_buf()));
    if opened.len() > OPENED_LIMIT {
        opened.remove(0);
    }
}

fn opened_path(track_id: &str) -> Option<PathBuf> {
    let opened = OPENED.lock().ok()?;
    opened
        .iter()
        .find(|(id, _)| id == track_id)
        .map(|(_, path)| path.clone())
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
        if is_audio(&path) {
            out.push(path);
        }
    }
}

pub fn read_track(state: &AppState, path: &Path) -> Option<Track> {
    read_probed(state, path).map(|probed| probed.0)
}

pub fn read_probed(state: &AppState, path: &Path) -> Option<(Track, String, Option<i64>)> {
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
    let genre = tag
        .and_then(|value| value.genre())
        .map(|value| value.to_string())
        .unwrap_or_default();
    let year = tag
        .and_then(|value| {
            value
                .get_string(lofty::tag::ItemKey::Year)
                .or_else(|| value.get_string(lofty::tag::ItemKey::RecordingDate))
                .or_else(|| value.get_string(lofty::tag::ItemKey::OriginalReleaseDate))
        })
        .and_then(|text| text.chars().take(4).collect::<String>().parse::<i64>().ok());
    Some((
        Track {
            id: format!("local:{}", cache::cache_key(&path.to_string_lossy())),
            source: SourceId::Local,
            title,
            artist,
            album,
            artwork_url,
            duration_ms,
            explicit: false,
        },
        genre,
        year,
    ))
}

pub fn search(state: &AppState, query: &str) -> SearchResult {
    SearchResult {
        top: crate::sources::library::search(state, query),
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
    let Ok(connection) = state.db() else {
        return Vec::new();
    };
    let Ok(mut statement) = connection
        .prepare("SELECT payload FROM local_tracks WHERE id != ?1 ORDER BY rowid DESC LIMIT 12")
    else {
        return Vec::new();
    };
    let Ok(rows) = statement.query_map([&track.id], |row| row.get::<_, String>(0)) else {
        return Vec::new();
    };
    rows.flatten()
        .filter_map(|payload| serde_json::from_str::<Track>(&payload).ok())
        .collect()
}

pub fn is_indexed(state: &AppState, path: &Path) -> bool {
    let Ok(connection) = state.db() else {
        return false;
    };
    connection
        .query_row(
            "SELECT 1 FROM local_tracks WHERE path = ?1 COLLATE NOCASE",
            [path.to_string_lossy().to_string()],
            |_| Ok(()),
        )
        .is_ok()
}

pub fn path_for(state: &AppState, track_id: &str) -> Option<PathBuf> {
    indexed_path(state, track_id).or_else(|| opened_path(track_id))
}

fn indexed_path(state: &AppState, track_id: &str) -> Option<PathBuf> {
    let connection = state.db().ok()?;
    let mut statement = connection
        .prepare("SELECT path FROM local_tracks WHERE id = ?1")
        .ok()?;
    let path: String = statement.query_row([track_id], |row| row.get(0)).ok()?;
    Some(PathBuf::from(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("noxglow-local-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("temp dir");
        path
    }

    #[test]
    fn a_folder_is_accepted() {
        let root = temp_root("folder");
        let path = folder(&root.to_string_lossy()).expect("folder");
        assert_eq!(path, root);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_file_is_not_a_folder() {
        let root = temp_root("file-as-folder");
        let file = root.join("song.mp3");
        std::fs::write(&file, b"x").expect("file");
        let error = folder(&file.to_string_lossy()).expect_err("file");
        assert!(matches!(error, AppError::InvalidInput(_)));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_missing_folder_is_an_error() {
        let root = temp_root("missing");
        let error = folder(&root.join("gone").to_string_lossy()).expect_err("missing");
        assert!(matches!(error, AppError::InvalidInput(_)));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn collect_keeps_only_audio_files() {
        let root = temp_root("extensions");
        for name in ["a.mp3", "b.flac", "notes.txt", "cover.jpg", "README"] {
            std::fs::write(root.join(name), b"x").expect("file");
        }
        let mut files = Vec::new();
        collect(&root, 0, &mut files);
        assert_eq!(files.len(), 2);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn collect_accepts_extensions_in_any_case() {
        let root = temp_root("upper");
        for name in ["A.MP3", "B.Flac", "C.M4A", "D.Ogg", "E.WAV"] {
            std::fs::write(root.join(name), b"x").expect("file");
        }
        let mut files = Vec::new();
        collect(&root, 0, &mut files);
        assert_eq!(files.len(), 5);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn collect_walks_up_to_max_depth() {
        let root = temp_root("depth");
        let mut deep = root.clone();
        for level in 0..=MAX_DEPTH {
            deep = deep.join(format!("n{level}"));
            std::fs::create_dir_all(&deep).expect("dir");
            std::fs::write(deep.join(format!("song-{level}.mp3")), b"x").expect("file");
        }
        let mut files = Vec::new();
        collect(&root, 0, &mut files);
        assert_eq!(files.len(), MAX_DEPTH);
        assert!(!files
            .iter()
            .any(|file| file.ends_with(format!("song-{MAX_DEPTH}.mp3"))));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn formats_that_cannot_play_are_left_out() {
        for name in ["a.opus", "b.wma", "c.txt", "mp3"] {
            assert!(!is_audio(Path::new(name)), "{name}");
        }
        assert!(is_audio(Path::new("d.AIF")));
    }

    #[test]
    fn an_opened_file_is_found_without_being_in_the_library() {
        remember_opened("local:opened-test", Path::new("C:/loose/song.mp3"));
        assert_eq!(
            opened_path("local:opened-test"),
            Some(PathBuf::from("C:/loose/song.mp3"))
        );
        assert_eq!(opened_path("local:never-opened"), None);
    }

    #[test]
    fn collect_ignores_a_missing_folder() {
        let mut files = Vec::new();
        collect(
            Path::new("C:/noxglow-folder-that-is-not-there"),
            0,
            &mut files,
        );
        assert!(files.is_empty());
    }
}
