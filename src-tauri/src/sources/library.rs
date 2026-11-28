use crate::contract::{SearchResult, Track};
use crate::error::{AppError, Result};
use crate::sources::local;
use crate::state::AppState;
use notify::{RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

const DEBOUNCE: Duration = Duration::from_millis(1_500);
const SEARCH_LIMIT: usize = 60;
pub const EVENT: &str = "library-changed";

fn under_root(path: &str, root: &Path) -> bool {
    Path::new(path).starts_with(root)
}

#[derive(Debug, Default)]
pub struct ScanSummary {
    pub indexed: usize,
    pub added: Vec<Track>,
    pub removed: Vec<String>,
}

impl ScanSummary {
    fn payload(&self) -> serde_json::Value {
        serde_json::json!({
            "tracks": self.indexed,
            "added": self.added,
            "removed": self.removed,
        })
    }
}

fn prune(connection: &rusqlite::Connection, root: &Path) -> Result<Vec<String>> {
    let mut statement = connection.prepare("SELECT id, path FROM local_tracks")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut removed = Vec::new();
    for row in rows.flatten() {
        if under_root(&row.1, root) && !Path::new(&row.1).is_file() {
            connection.execute("DELETE FROM local_tracks WHERE id = ?1", [&row.0])?;
            removed.push(row.0);
        }
    }
    Ok(removed)
}

fn known(connection: &rusqlite::Connection, id: &str) -> bool {
    connection
        .query_row("SELECT 1 FROM local_tracks WHERE id = ?1", [id], |_| Ok(()))
        .is_ok()
}

pub fn scan_root(state: &AppState, root: &Path) -> Result<ScanSummary> {
    if !root.is_dir() {
        return Err(AppError::InvalidInput(
            "the library folder is not available right now".into(),
        ));
    }
    let mut files = Vec::new();
    local::collect(root, 0, &mut files);
    let mut summary = ScanSummary::default();
    let connection = state.db()?;
    for file in files {
        if let Some(track) = local::read_track(state, &file) {
            let is_new = !known(&connection, &track.id);
            let payload = serde_json::to_string(&track)?;
            connection.execute(
                "INSERT INTO local_tracks (id, path, payload, added_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET path = excluded.path, payload = excluded.payload",
                rusqlite::params![
                    track.id,
                    file.to_string_lossy().to_string(),
                    payload,
                    crate::state::now_ms()
                ],
            )?;
            summary.indexed += 1;
            if is_new {
                summary.added.push(track);
            }
        }
    }
    summary.removed = prune(&connection, root)?;
    tracing::info!(
        indexed = summary.indexed,
        added = summary.added.len(),
        removed = summary.removed.len(),
        root = %root.display(),
        "library scanned"
    );
    Ok(summary)
}

pub fn search(state: &AppState, query: &str) -> Vec<Track> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    local::all_tracks(state)
        .into_iter()
        .filter(|track| {
            track.title.to_lowercase().contains(&needle)
                || track.artist.to_lowercase().contains(&needle)
                || track.album.to_lowercase().contains(&needle)
        })
        .take(SEARCH_LIMIT)
        .collect()
}

pub fn search_result(state: &AppState, query: &str) -> SearchResult {
    SearchResult {
        top: search(state, query),
        artists: Vec::new(),
        albums: Vec::new(),
    }
}

pub fn watch(app: &AppHandle, state: Arc<AppState>, root: PathBuf) -> Result<()> {
    let (sender, receiver) = mpsc::channel::<()>();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if event.is_ok() {
            let _ = sender.send(());
        }
    })
    .map_err(|error| AppError::Message(format!("watcher failed: {error}")))?;
    watcher
        .watch(&root, RecursiveMode::Recursive)
        .map_err(|error| AppError::Message(format!("watch failed: {error}")))?;
    let mut slot = state
        .library_watcher
        .lock()
        .map_err(|_| AppError::Message("watcher lock poisoned".into()))?;
    *slot = Some(watcher);
    let app = app.clone();
    std::thread::spawn(move || loop {
        match receiver.recv_timeout(Duration::from_secs(30)) {
            Ok(()) => {
                std::thread::sleep(DEBOUNCE);
                while receiver.try_recv().is_ok() {}
                let state = app.state::<Arc<AppState>>().inner().clone();
                match scan_root(&state, &root) {
                    Ok(summary) => {
                        let _ = app.emit(EVENT, summary.payload());
                    }
                    Err(error) => {
                        tracing::warn!(%error, root = %root.display(), "library folder unreachable");
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        }
    });
    Ok(())
}

#[tauri::command]
pub async fn scan_library(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    path: String,
) -> Result<usize> {
    let state = state.inner().clone();
    let root = local::folder(&path)?;
    let folder = root.clone();
    let summary = tokio::task::spawn_blocking(move || scan_root(&state, &folder))
        .await
        .map_err(|error| AppError::Message(error.to_string()))??;
    watch(&app, state_from_app(&app)?, root.clone())?;
    app.emit(EVENT, summary.payload())
        .map_err(|error| AppError::Message(error.to_string()))?;
    Ok(summary.indexed)
}

fn state_from_app(app: &AppHandle) -> Result<Arc<AppState>> {
    app.try_state::<Arc<AppState>>()
        .map(|state| state.inner().clone())
        .ok_or_else(|| AppError::Message("state missing".into()))
}

#[tauri::command]
pub fn search_library(state: State<'_, Arc<AppState>>, query: String) -> Vec<Track> {
    search(&state, &query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("noxglow-lib-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temp dir");
        path
    }

    #[test]
    fn paths_under_root_are_detected() {
        let root = Path::new("C:/music");
        assert!(under_root("C:/music/album/song.mp3", root));
        assert!(!under_root("C:/other/song.mp3", root));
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

    #[test]
    fn prune_reports_every_removed_id() {
        let connection = memory();
        let root = temp_root("prune");
        let gone = root.join("gone.mp3");
        let outside = std::env::temp_dir().join("noxglow-outside.mp3");
        fs::write(&outside, b"x").expect("outside file");
        for (id, path) in [
            ("local:gone", gone.to_string_lossy().to_string()),
            ("local:outside", outside.to_string_lossy().to_string()),
        ] {
            connection
                .execute(
                    "INSERT INTO local_tracks (id, path, payload, added_at) VALUES (?1, ?2, ?3, 0)",
                    rusqlite::params![id, path, "{}"],
                )
                .expect("insert");
        }
        let removed = prune(&connection, &root).expect("prune");
        assert_eq!(removed, vec!["local:gone".to_string()]);
        assert!(!known(&connection, "local:gone"));
        assert!(known(&connection, "local:outside"));
        fs::remove_file(&outside).ok();
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn summary_payload_carries_what_changed() {
        let summary = ScanSummary {
            indexed: 3,
            added: Vec::new(),
            removed: vec!["local:gone".into()],
        };
        let payload = summary.payload();
        assert_eq!(payload["tracks"], 3);
        assert_eq!(payload["removed"][0], "local:gone");
        assert!(payload["added"].as_array().is_some());
    }

    #[test]
    fn a_disconnected_folder_is_an_error() {
        assert!(local::folder("C:/noxglow-folder-that-is-not-there").is_err());
    }

    #[test]
    fn collect_finds_audio_recursively() {
        let root = temp_root("collect");
        let nested = root.join("album with spaces");
        fs::create_dir_all(&nested).expect("nested");
        fs::write(root.join("uno.mp3"), b"x").expect("file");
        fs::write(nested.join("dos ñandú.flac"), b"x").expect("file");
        fs::write(root.join("leeme.txt"), b"x").expect("file");
        let mut files = Vec::new();
        local::collect(&root, 0, &mut files);
        assert_eq!(files.len(), 2);
        fs::remove_dir_all(&root).ok();
    }
}
