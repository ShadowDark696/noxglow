use crate::contract::StorageUsage;
use crate::error::Result;
use crate::state::AppState;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

pub const ARTWORK_BUDGET: u64 = 200 * 1024 * 1024;
const LOG_BUDGET: u64 = 32 * 1024 * 1024;
const LYRICS_ROWS: usize = 4000;
const BACKUPS: usize = 3;
const VACUUM_EVERY_SECONDS: u64 = 7 * 24 * 60 * 60;

fn dir_size(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|entry| entry.metadata().ok())
        .filter(|metadata| metadata.is_file())
        .map(|metadata| metadata.len())
        .sum()
}

fn database_bytes(db_path: &Path) -> u64 {
    let sidecar = |suffix: &str| {
        let mut name = db_path.as_os_str().to_os_string();
        name.push(suffix);
        std::fs::metadata(PathBuf::from(name))
            .map(|metadata| metadata.len())
            .unwrap_or(0)
    };
    let main = std::fs::metadata(db_path)
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    main + sidecar("-wal") + sidecar("-shm")
}

pub(crate) fn integrity_ok(connection: &Connection) -> bool {
    connection
        .query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
        .map(|report| report == "ok")
        .unwrap_or(false)
}

pub(crate) fn quarantine(db_path: &Path) -> Result<PathBuf> {
    let stamp = crate::state::now_ms();
    let mut name = db_path.as_os_str().to_os_string();
    name.push(format!(".{stamp}.corrupt"));
    let target = PathBuf::from(name);
    std::fs::rename(db_path, &target)?;
    for suffix in ["-wal", "-shm"] {
        let mut side: std::ffi::OsString = db_path.as_os_str().to_os_string();
        side.push(suffix);
        let _ = std::fs::remove_file(PathBuf::from(side));
    }
    Ok(target)
}

pub(crate) fn backup_database(db_path: &Path) -> Result<Option<PathBuf>> {
    let size = std::fs::metadata(db_path)
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    if size == 0 {
        return Ok(None);
    }
    let folder = backup_dir(db_path);
    std::fs::create_dir_all(&folder)?;
    let target = folder.join(format!("noxglow-{}.db", crate::state::now_ms()));
    if std::fs::copy(db_path, &target).is_err() {
        let _ = std::fs::remove_file(&target);
        return Ok(None);
    }
    rotate(&folder, BACKUPS);
    Ok(Some(target))
}

fn backup_dir(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .map(|parent| parent.join("backups"))
        .unwrap_or_else(|| PathBuf::from("backups"))
}

fn rotate(folder: &Path, keep: usize) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    let mut files: Vec<(PathBuf, std::time::SystemTime)> = entries
        .flatten()
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            if !metadata.is_file() {
                return None;
            }
            let modified = metadata.modified().unwrap_or(std::time::UNIX_EPOCH);
            Some((entry.path(), modified))
        })
        .collect();
    files.sort_by_key(|(_, modified)| *modified);
    let excess = files.len().saturating_sub(keep);
    for (path, _) in files.into_iter().take(excess) {
        let _ = std::fs::remove_file(path);
    }
}

fn prune_logs(dir: &Path, max_bytes: u64) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(PathBuf, u64, std::time::SystemTime)> = entries
        .flatten()
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            if !metadata.is_file() {
                return None;
            }
            let modified = metadata.modified().unwrap_or(std::time::UNIX_EPOCH);
            Some((entry.path(), metadata.len(), modified))
        })
        .collect();
    let total: u64 = files.iter().map(|(_, size, _)| size).sum();
    if total <= max_bytes {
        return;
    }
    files.sort_by_key(|(_, _, modified)| *modified);
    let mut remaining = total;
    for (path, size, _) in files {
        if remaining <= max_bytes {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            remaining = remaining.saturating_sub(size);
        }
    }
}

fn trim_lyrics(connection: &Connection, keep: usize) -> Result<usize> {
    let removed = connection.execute(
        "DELETE FROM lyrics_cache WHERE key NOT IN (
             SELECT key FROM lyrics_cache ORDER BY fetched_at DESC LIMIT ?1
         )",
        [keep as i64],
    )?;
    Ok(removed)
}

fn vacuum_if_due(connection: &Connection, stamp: &Path) {
    let now = (crate::state::now_ms() / 1000) as u64;
    let last = std::fs::read_to_string(stamp)
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(0);
    if now.saturating_sub(last) < VACUUM_EVERY_SECONDS {
        return;
    }
    match connection.execute_batch("VACUUM") {
        Ok(()) => {
            let _ = std::fs::write(stamp, now.to_string());
        }
        Err(error) => tracing::warn!(%error, "database vacuum failed"),
    }
}

fn vacuum_stamp(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .map(|parent| parent.join("vacuum.stamp"))
        .unwrap_or_else(|| PathBuf::from("vacuum.stamp"))
}

fn lyrics_bytes(state: &AppState) -> u64 {
    state
        .db()
        .ok()
        .and_then(|connection| {
            connection
                .query_row(
                    "SELECT COALESCE(SUM(LENGTH(payload)), 0) FROM lyrics_cache",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .ok()
        })
        .unwrap_or(0)
        .max(0) as u64
}

fn usage_at(
    db_path: &Path,
    artwork_dir: &Path,
    lyrics: u64,
    logs_dir: Option<&Path>,
    clips: u64,
) -> StorageUsage {
    StorageUsage {
        database: database_bytes(db_path),
        artwork: dir_size(artwork_dir),
        lyrics,
        logs: logs_dir.map(dir_size).unwrap_or(0),
        clips,
    }
}

pub fn usage(state: &AppState) -> StorageUsage {
    usage_at(
        &state.db_path,
        &state.cache_dir,
        lyrics_bytes(state),
        crate::logs::dir().as_deref(),
        crate::wallpaper::motion::cache_size(),
    )
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let state = app.state::<Arc<AppState>>().inner().clone();
        let _ = tokio::task::spawn_blocking(move || {
            if let Some(dir) = crate::logs::dir() {
                prune_logs(&dir, LOG_BUDGET);
            }
            crate::art::cache::prune(&state.cache_dir, ARTWORK_BUDGET);
            if let Ok(connection) = state.db() {
                if let Err(error) = trim_lyrics(&connection, LYRICS_ROWS) {
                    tracing::warn!(%error, "lyrics cache could not be trimmed");
                }
                vacuum_if_due(&connection, &vacuum_stamp(&state.db_path));
            }
        })
        .await;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("noxglow-storage-{}-{name}", crate::state::now_ms()));
        fs::create_dir_all(&dir).expect("dir");
        dir
    }

    #[test]
    fn folder_sizes_add_every_file() {
        let dir = temp_dir("size");
        fs::write(dir.join("a.log"), b"12345").expect("a");
        fs::write(dir.join("b.log"), b"123").expect("b");
        assert_eq!(dir_size(&dir), 8);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn backups_keep_only_the_last_three() {
        let dir = temp_dir("backups");
        let folder = dir.join("backups");
        fs::create_dir_all(&folder).expect("folder");
        for index in 0..5 {
            fs::write(folder.join(format!("noxglow-{index}.db")), b"db").expect("file");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        rotate(&folder, BACKUPS);
        let mut left: Vec<String> = fs::read_dir(&folder)
            .expect("read")
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        left.sort();
        assert_eq!(left.len(), 3);
        assert!(!left.contains(&"noxglow-0.db".to_string()));
        assert!(!left.contains(&"noxglow-1.db".to_string()));
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_fresh_database_passes_the_integrity_check() {
        let dir = temp_dir("integrity");
        let connection = Connection::open(dir.join("noxglow.db")).expect("open");
        connection
            .execute_batch("CREATE TABLE sample (id INTEGER PRIMARY KEY)")
            .expect("schema");
        assert!(integrity_ok(&connection));
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn quarantine_moves_the_broken_database_aside() {
        let dir = temp_dir("quarantine");
        let path = dir.join("noxglow.db");
        fs::write(&path, b"not sqlite").expect("file");
        let moved = quarantine(&path).expect("quarantine");
        assert!(!path.exists());
        assert!(moved.exists());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn logs_are_pruned_from_the_oldest() {
        let dir = temp_dir("logs");
        let old = dir.join("old.log");
        fs::write(&old, vec![0u8; 600]).expect("old");
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(dir.join("new.log"), vec![0u8; 600]).expect("new");
        prune_logs(&dir, 700);
        assert!(!old.exists());
        assert!(dir.join("new.log").exists());
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn lyrics_keep_the_newest_rows() {
        let dir = temp_dir("lyrics");
        let connection = Connection::open(dir.join("noxglow.db")).expect("open");
        connection
            .execute_batch(
                "CREATE TABLE lyrics_cache (key TEXT PRIMARY KEY, payload TEXT NOT NULL, fetched_at INTEGER NOT NULL);",
            )
            .expect("schema");
        for index in 0..10 {
            connection
                .execute(
                    "INSERT INTO lyrics_cache (key, payload, fetched_at) VALUES (?1, ?2, ?3)",
                    (format!("k{index}"), "line", index),
                )
                .expect("insert");
        }
        assert_eq!(trim_lyrics(&connection, 4).expect("trim"), 6);
        let left: i64 = connection
            .query_row("SELECT COUNT(*) FROM lyrics_cache", [], |row| row.get(0))
            .expect("count");
        assert_eq!(left, 4);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn usage_counts_every_category_by_its_own_folder() {
        let dir = temp_dir("usage");
        let db = dir.join("noxglow.db");
        fs::write(&db, vec![0u8; 400]).expect("db");
        fs::write(dir.join("noxglow.db-wal"), vec![0u8; 100]).expect("wal");
        let artwork = dir.join("artwork");
        fs::create_dir_all(&artwork).expect("artwork");
        fs::write(artwork.join("a.img"), vec![0u8; 900]).expect("artwork file");
        let logs = dir.join("logs");
        fs::create_dir_all(&logs).expect("logs");
        fs::write(logs.join("noxglow.log"), vec![0u8; 250]).expect("log");
        let usage = usage_at(&db, &artwork, 65, Some(&logs), 33);
        assert_eq!(usage.database, 500);
        assert_eq!(usage.artwork, 900);
        assert_eq!(usage.lyrics, 65);
        assert_eq!(usage.logs, 250);
        assert_eq!(usage.clips, 33);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_fresh_stamp_skips_the_vacuum() {
        let dir = temp_dir("vacuum");
        let stamp = dir.join("vacuum.stamp");
        fs::write(&stamp, (crate::state::now_ms() / 1000).to_string()).expect("stamp");
        let before = fs::read_to_string(&stamp).expect("read");
        let connection = Connection::open(dir.join("noxglow.db")).expect("open");
        vacuum_if_due(&connection, &stamp);
        assert_eq!(fs::read_to_string(&stamp).expect("read"), before);
        fs::remove_dir_all(dir).ok();
    }
}
