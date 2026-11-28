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

fn prune(connection: &rusqlite::Connection, root: &Path) -> Result<usize> {
    let mut statement = connection.prepare("SELECT id, path FROM local_tracks")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut removed = 0;
    for row in rows.flatten() {
        if under_root(&row.1, root) && !Path::new(&row.1).is_file() {
            connection.execute("DELETE FROM local_tracks WHERE id = ?1", [row.0])?;
            removed += 1;
        }
    }
    Ok(removed)
}

pub fn scan_root(state: &AppState, root: &Path) -> Result<usize> {
    let mut files = Vec::new();
    local::collect(root, 0, &mut files);
    let mut indexed = 0;
    let connection = state.db()?;
    for file in files {
        if let Some(track) = local::read_track(state, &file) {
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
            indexed += 1;
        }
    }
    let removed = prune(&connection, root)?;
    tracing::info!(indexed, removed, root = %root.display(), "library scanned");
    Ok(indexed)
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
                let result = scan_root(&state, &root);
                if let Ok(count) = result {
                    let _ = app.emit(EVENT, serde_json::json!({ "tracks": count }));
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
    let count = tokio::task::spawn_blocking(move || scan_root(&state, &folder))
        .await
        .map_err(|error| AppError::Message(error.to_string()))??;
    watch(&app, state_from_app(&app)?, root.clone())?;
    app.emit(EVENT, serde_json::json!({ "tracks": count }))
        .map_err(|error| AppError::Message(error.to_string()))?;
    Ok(count)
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
