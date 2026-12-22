use crate::contract::{LocalFolder, LocalFolderAdded, LocalFolders};
use crate::error::{AppError, Result};
use crate::events::{emit, Event};
use crate::sources::{library, local};
use crate::state::AppState;
use rusqlite::{Connection, TransactionBehavior};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Manager};

const FIRST_LOOK: Duration = Duration::from_secs(4);
const NEXT_LOOK: Duration = Duration::from_secs(30);

static WAKE: OnceLock<Sender<()>> = OnceLock::new();
static TURN: Mutex<()> = Mutex::new(());

pub fn take_turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn tidy(path: &Path) -> PathBuf {
    path.components().collect()
}

fn text(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

pub fn roots(connection: &Connection) -> Result<Vec<PathBuf>> {
    library::migrate(connection)?;
    let mut statement =
        connection.prepare("SELECT path FROM library_folders ORDER BY path COLLATE NOCASE")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    Ok(rows.flatten().map(PathBuf::from).collect())
}

fn remember(connection: &Connection, folder: &Path) -> Result<Option<PathBuf>> {
    let known = roots(connection)?;
    if let Some(root) = known
        .iter()
        .find(|root| library::under_root(&text(folder), root))
    {
        return Ok(Some(root.clone()));
    }
    for inner in known
        .iter()
        .filter(|root| library::under_root(&text(root), folder))
    {
        connection.execute("DELETE FROM library_folders WHERE path = ?1", [text(inner)])?;
    }
    connection.execute(
        "INSERT INTO library_folders (path, added_at) VALUES (?1, ?2)",
        rusqlite::params![text(folder), crate::state::now_ms()],
    )?;
    Ok(None)
}

fn forget(connection: &Connection, folder: &Path) -> Result<Vec<String>> {
    let deleted = connection.execute(
        "DELETE FROM library_folders WHERE path = ?1",
        [text(folder)],
    )?;
    if deleted == 0 {
        return Err(AppError::InvalidInput(
            "that folder is not in the library".into(),
        ));
    }
    library::drop_tree(connection, folder)
}

fn forget_loose(connection: &Connection) -> Result<Vec<String>> {
    let known = roots(connection)?;
    let rows: Vec<(String, String)> = {
        let mut statement = connection.prepare("SELECT id, path FROM local_tracks")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.flatten().collect()
    };
    let mut removed = Vec::new();
    for (id, path) in rows {
        if known.iter().any(|root| library::under_root(&path, root)) {
            continue;
        }
        connection.execute("DELETE FROM local_tracks WHERE id = ?1", [&id])?;
        removed.push(id);
    }
    Ok(removed)
}

fn describe(connection: &Connection) -> Result<LocalFolders> {
    let mut folders = Vec::new();
    for root in roots(connection)? {
        folders.push(LocalFolder {
            tracks: library::count_under(connection, &root)?,
            available: root.is_dir(),
            path: text(&root),
        });
    }
    let covered: usize = folders.iter().map(|folder| folder.tracks).sum();
    Ok(LocalFolders {
        loose: library::total(connection).saturating_sub(covered),
        folders,
    })
}

pub fn list(state: &AppState) -> Result<LocalFolders> {
    describe(&state.db()?)
}

pub fn add(app: &AppHandle, state: &AppState, path: &str) -> Result<LocalFolderAdded> {
    let folder = tidy(&local::folder(path)?);
    if !folder.is_absolute() {
        return Err(AppError::InvalidInput(
            "the folder needs a full path".into(),
        ));
    }
    let _turn = take_turn();
    let covering = remember(&state.db()?, &folder)?;
    let root = covering.clone().unwrap_or(folder);
    let summary = library::scan_root(state, &root)?;
    wake();
    if summary.is_changed() {
        emit(app, Event::LibraryChanged(summary.change()));
    }
    Ok(LocalFolderAdded {
        path: text(&root),
        tracks: summary.indexed,
        added: summary.added.len(),
        known: covering.is_some(),
    })
}

pub fn remove(app: &AppHandle, state: &AppState, path: Option<&str>) -> Result<LocalFolders> {
    let _turn = take_turn();
    let mut connection = state.db()?;
    library::migrate(&connection)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let removed = match path {
        Some(path) => forget(&transaction, Path::new(path))?,
        None => forget_loose(&transaction)?,
    };
    crate::playlists::smart::apply_changes(&transaction, &[], &removed)?;
    transaction.commit()?;
    wake();
    tracing::info!(removed = removed.len(), "library folder removed");
    let summary = library::ScanSummary {
        indexed: library::total(&connection),
        added: Vec::new(),
        removed,
    };
    if summary.is_changed() {
        emit(app, Event::LibraryChanged(summary.change()));
    }
    describe(&connection)
}

fn wake() {
    if let Some(sender) = WAKE.get() {
        let _ = sender.send(());
    }
}

fn reachable(state: &AppState) -> Vec<PathBuf> {
    state
        .db()
        .and_then(|connection| roots(&connection))
        .unwrap_or_default()
        .into_iter()
        .filter(|root| root.is_dir())
        .collect()
}

fn refresh(app: &AppHandle, state: &AppState, root: &PathBuf) {
    let _turn = take_turn();
    if !reachable(state).contains(root) {
        return;
    }
    match library::scan_root(state, root) {
        Ok(summary) if summary.is_changed() => emit(app, Event::LibraryChanged(summary.change())),
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(%error, root = %root.display(), "library folder could not be checked");
        }
    }
}

pub fn spawn(app: AppHandle) {
    let (sender, receiver) = mpsc::channel();
    if WAKE.set(sender).is_err() {
        return;
    }
    std::thread::spawn(move || {
        let state = app.state::<Arc<AppState>>().inner().clone();
        let mut watched: Vec<PathBuf> = Vec::new();
        let mut pause = FIRST_LOOK;
        while !matches!(
            receiver.recv_timeout(pause),
            Err(RecvTimeoutError::Disconnected)
        ) {
            pause = NEXT_LOOK;
            let present = reachable(&state);
            if present == watched {
                continue;
            }
            if let Err(error) = library::watch(&app, &state, &present) {
                tracing::warn!(%error, "library folders are not being watched");
            }
            for root in present.iter().filter(|root| !watched.contains(root)) {
                refresh(&app, &state, root);
            }
            watched = present;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory() -> Connection {
        let connection = Connection::open_in_memory().expect("db");
        library::migrate(&connection).expect("migrate");
        connection
    }

    fn song(connection: &Connection, path: &str) {
        connection
            .execute(
                "INSERT INTO local_tracks (id, path, payload, added_at) VALUES (?1, ?1, '{}', 1)",
                [path],
            )
            .expect("song");
    }

    #[test]
    fn a_folder_inside_a_known_one_is_already_covered() {
        let connection = memory();
        assert_eq!(
            remember(&connection, Path::new("C:/music")).expect("first"),
            None
        );
        assert_eq!(
            remember(&connection, Path::new("C:/music/rock")).expect("inner"),
            Some(PathBuf::from("C:/music"))
        );
        assert_eq!(roots(&connection).expect("roots").len(), 1);
    }

    #[test]
    fn a_parent_replaces_the_folders_it_contains() {
        let connection = memory();
        for path in ["C:/music/rock", "C:/music/jazz", "C:/musica"] {
            remember(&connection, Path::new(path)).expect("folder");
        }
        remember(&connection, Path::new("C:/music")).expect("parent");
        assert_eq!(
            roots(&connection).expect("roots"),
            vec![PathBuf::from("C:/music"), PathBuf::from("C:/musica")]
        );
    }

    #[test]
    fn removing_a_folder_leaves_the_others_alone() {
        let connection = memory();
        for path in ["C:/music", "C:/musica"] {
            remember(&connection, Path::new(path)).expect("folder");
        }
        song(&connection, "C:/music/a.mp3");
        song(&connection, "C:/musica/b.mp3");
        let removed = forget(&connection, Path::new("C:/music")).expect("forget");
        assert_eq!(removed, vec!["C:/music/a.mp3".to_string()]);
        let left = describe(&connection).expect("describe");
        assert_eq!(left.folders.len(), 1);
        assert_eq!(left.folders[0].tracks, 1);
        assert_eq!(left.loose, 0);
    }

    #[test]
    fn an_unknown_folder_removes_nothing() {
        let connection = memory();
        song(&connection, "C:/music/a.mp3");
        assert!(forget(&connection, Path::new("C:/music")).is_err());
        assert_eq!(library::total(&connection), 1);
    }

    #[test]
    fn songs_from_older_versions_count_as_loose() {
        let connection = memory();
        remember(&connection, Path::new("C:/music")).expect("folder");
        song(&connection, "C:/music/a.mp3");
        song(&connection, "D:/old/b.mp3");
        assert_eq!(describe(&connection).expect("describe").loose, 1);
        assert_eq!(
            forget_loose(&connection).expect("loose"),
            vec!["D:/old/b.mp3".to_string()]
        );
        assert_eq!(describe(&connection).expect("describe").loose, 0);
    }

    #[test]
    fn a_missing_folder_is_listed_as_unavailable() {
        let connection = memory();
        remember(&connection, Path::new("C:/noxglow-not-here")).expect("folder");
        assert!(!describe(&connection).expect("describe").folders[0].available);
    }

    #[test]
    fn trailing_separators_do_not_make_a_new_folder() {
        assert_eq!(tidy(Path::new("C:/music/")), tidy(Path::new("C:/music")));
    }

    #[cfg(windows)]
    #[test]
    fn another_casing_is_the_same_folder() {
        let connection = memory();
        remember(&connection, Path::new("C:/Music")).expect("folder");
        assert!(remember(&connection, Path::new("c:/music/Rock"))
            .expect("inner")
            .is_some());
    }
}
