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
const SEARCH_LIMIT: usize = 40;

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
            push_file(out, path);
        }
    }
}

fn push_file(out: &mut Vec<PathBuf>, path: PathBuf) {
    if out.len() < MAX_FILES {
        out.push(path);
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
    let tracks = state
        .db()
        .map(|connection| matching(load_tracks(&connection), query))
        .unwrap_or_default();
    SearchResult {
        top: tracks,
        artists: Vec::new(),
        albums: Vec::new(),
    }
}

fn matching(tracks: Vec<Track>, query: &str) -> Vec<Track> {
    let needle = query.to_lowercase();
    tracks
        .into_iter()
        .filter(|track| {
            track.title.to_lowercase().contains(&needle)
                || track.artist.to_lowercase().contains(&needle)
                || track.album.to_lowercase().contains(&needle)
        })
        .take(SEARCH_LIMIT)
        .collect()
}

fn load_tracks(connection: &rusqlite::Connection) -> Vec<Track> {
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

pub fn all_tracks(state: &AppState) -> Vec<Track> {
    let Ok(connection) = state.db() else {
        return Vec::new();
    };
    load_tracks(&connection)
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

    fn memory() -> rusqlite::Connection {
        let connection = rusqlite::Connection::open_in_memory().expect("db");
        connection
            .execute_batch(
                "CREATE TABLE local_tracks (
                    id TEXT PRIMARY KEY,
                    path TEXT NOT NULL,
                    payload TEXT NOT NULL,
                    added_at INTEGER NOT NULL
                );",
            )
            .expect("schema");
        connection
    }

    fn track(id: &str, title: &str, artist: &str, album: &str) -> Track {
        Track {
            id: format!("local:{id}"),
            source: SourceId::Local,
            title: title.into(),
            artist: artist.into(),
            album: album.into(),
            artwork_url: None,
            duration_ms: 1_000,
            explicit: false,
        }
    }

    fn seed(connection: &rusqlite::Connection, tracks: &[Track]) {
        for track in tracks {
            connection
                .execute(
                    "INSERT INTO local_tracks (id, path, payload, added_at) VALUES (?1, ?2, ?3, 0)",
                    rusqlite::params![
                        track.id,
                        format!("C:/music/{}", track.id),
                        serde_json::to_string(track).expect("payload")
                    ],
                )
                .expect("insert");
        }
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
        for name in ["A.MP3", "B.Flac", "C.M4A", "D.Opus", "E.WAV"] {
            std::fs::write(root.join(name), b"x").expect("file");
        }
        let mut files = Vec::new();
        collect(&root, 0, &mut files);
        assert_eq!(files.len(), 5);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn collect_walks_up_to_eight_levels() {
        let root = temp_root("depth");
        let mut deep = root.clone();
        for level in 0..9 {
            deep = deep.join(format!("n{level}"));
            std::fs::create_dir_all(&deep).expect("dir");
            std::fs::write(deep.join(format!("song-{level}.mp3")), b"x").expect("file");
        }
        let mut files = Vec::new();
        collect(&root, 0, &mut files);
        assert_eq!(files.len(), 8);
        assert!(!files.iter().any(|file| file.ends_with("song-8.mp3")));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_file_fits_while_there_is_room() {
        let mut files = Vec::new();
        push_file(&mut files, PathBuf::from("song.mp3"));
        assert_eq!(files.len(), 1);
    }

    #[test]
    fn a_full_list_refuses_one_more_file() {
        let mut files: Vec<PathBuf> = (0..MAX_FILES)
            .map(|index| PathBuf::from(format!("{index}.mp3")))
            .collect();
        push_file(&mut files, PathBuf::from("one-too-many.mp3"));
        assert_eq!(files.len(), MAX_FILES);
        assert!(!files.iter().any(|file| file.ends_with("one-too-many.mp3")));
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

    #[test]
    fn search_matches_a_title_in_any_case() {
        let connection = memory();
        seed(
            &connection,
            &[track("1", "One More Time", "Daft Punk", "Discovery")],
        );
        let found = matching(load_tracks(&connection), "ONE MORE");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "One More Time");
    }

    #[test]
    fn search_matches_an_artist() {
        let connection = memory();
        seed(
            &connection,
            &[track("1", "One More Time", "Daft Punk", "Discovery")],
        );
        let found = matching(load_tracks(&connection), "daft");
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn search_matches_an_album() {
        let connection = memory();
        seed(
            &connection,
            &[track("1", "One More Time", "Daft Punk", "Discovery")],
        );
        assert_eq!(matching(load_tracks(&connection), "discovery").len(), 1);
    }

    #[test]
    fn upper_case_accents_still_match() {
        let connection = memory();
        seed(
            &connection,
            &[track("1", "ÑANDÚ", "Bomba Estéreo", "Amanecer")],
        );
        let tracks = load_tracks(&connection);
        assert_eq!(matching(tracks.clone(), "ñandú").len(), 1);
        assert_eq!(matching(tracks, "BOMBA ESTÉREO").len(), 1);
    }

    #[test]
    fn search_reports_the_newest_track_first() {
        let connection = memory();
        seed(
            &connection,
            &[
                track("old", "Song", "Artist", ""),
                track("new", "Song", "Artist", ""),
            ],
        );
        let found = matching(load_tracks(&connection), "song");
        assert_eq!(found[0].id, "local:new");
    }

    #[test]
    fn search_stops_at_forty() {
        let connection = memory();
        let tracks: Vec<Track> = (0..45)
            .map(|index| {
                track(
                    &format!("{index:02}"),
                    &format!("Song {index}"),
                    "Artist",
                    "",
                )
            })
            .collect();
        seed(&connection, &tracks);
        assert_eq!(
            matching(load_tracks(&connection), "song").len(),
            SEARCH_LIMIT
        );
    }

    #[test]
    fn a_broken_payload_is_skipped() {
        let connection = memory();
        seed(&connection, &[track("good", "Song", "Artist", "")]);
        connection
            .execute(
                "INSERT INTO local_tracks (id, path, payload, added_at)
                 VALUES ('local:bad', 'C:/music/bad.mp3', '{\"id\": 1}', 0)",
                [],
            )
            .expect("insert");
        let found = load_tracks(&connection);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "local:good");
    }

    #[test]
    fn an_empty_database_has_no_tracks() {
        assert!(load_tracks(&memory()).is_empty());
    }

    #[test]
    fn a_database_without_the_table_has_no_tracks() {
        let connection = rusqlite::Connection::open_in_memory().expect("db");
        assert!(load_tracks(&connection).is_empty());
    }
}
