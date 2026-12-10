use crate::contract::{LibraryChange, Track};
use crate::error::{AppError, Result};
use crate::sources::local;
use crate::state::AppState;
use notify::event::{EventKind, ModifyKind, RenameMode};
use notify::{RecursiveMode, Watcher};
use rusqlite::Connection;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};
use tauri::{AppHandle, Manager, State};

const DEBOUNCE: Duration = Duration::from_millis(1_500);
const SEARCH_LIMIT: usize = 60;
const SCHEMA_VERSION: i64 = 2;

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
    fn change(&self) -> LibraryChange {
        LibraryChange {
            tracks: self.indexed,
            added: self.added.clone(),
            removed: self.removed.clone(),
        }
    }
}

#[derive(Debug, Default)]
struct IndexCounts {
    indexed: usize,
    unchanged: usize,
    added: Vec<Track>,
    touched: Vec<String>,
    removed: Vec<String>,
    moved: usize,
}

impl IndexCounts {
    fn changed(&self) -> bool {
        self.indexed > 0 || !self.removed.is_empty() || self.moved > 0
    }
}

pub(crate) fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|character| match character {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            'ý' | 'ÿ' => 'y',
            other => other,
        })
        .collect()
}

pub(crate) fn fuzzy_score(haystack: &str, needle: &str) -> Option<i32> {
    if needle.is_empty() || haystack.is_empty() {
        return None;
    }
    if haystack == needle {
        return Some(1_000);
    }
    if haystack.starts_with(needle) {
        return Some(900);
    }
    if let Some(position) = haystack.find(needle) {
        return Some((600 - position as i32 * 2).max(100));
    }
    let mut score = 0i32;
    let mut last: Option<usize> = None;
    let mut previous: Option<char> = None;
    let mut wanted = needle.chars();
    let mut target = wanted.next()?;
    for (index, character) in haystack.chars().enumerate() {
        if character != target {
            previous = Some(character);
            continue;
        }
        score += 100;
        if last.is_none_or(|position| position + 1 == index) {
            score += 40;
        }
        if previous.is_none_or(|cursor| !cursor.is_alphanumeric()) {
            score += 60;
        }
        last = Some(index);
        previous = Some(character);
        match wanted.next() {
            Some(next) => target = next,
            None => return Some(score),
        }
    }
    None
}

fn track_score(title: &str, artist: &str, album: &str, needle: &str) -> Option<i32> {
    let title = fuzzy_score(title, needle).map(|score| score * 3 + 30);
    let artist = fuzzy_score(artist, needle).map(|score| score * 2);
    let album = fuzzy_score(album, needle);
    [title, artist, album].into_iter().flatten().max()
}

fn has_column(connection: &Connection, column: &str) -> bool {
    connection
        .prepare(&format!("SELECT {column} FROM local_tracks LIMIT 0"))
        .is_ok()
}

fn library_version(connection: &Connection) -> i64 {
    connection
        .query_row(
            "SELECT COALESCE((SELECT value FROM library_meta WHERE key = 'schema'), 0)",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0)
}

pub(crate) fn migrate(connection: &Connection) -> Result<()> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS local_tracks (
             id TEXT PRIMARY KEY,
             path TEXT NOT NULL,
             payload TEXT NOT NULL,
             added_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS library_meta (
             key TEXT PRIMARY KEY,
             value INTEGER NOT NULL
         );",
    )?;
    for (column, kind) in [
        ("size", "INTEGER NOT NULL DEFAULT 0"),
        ("modified_ms", "INTEGER NOT NULL DEFAULT 0"),
        ("title_folded", "TEXT NOT NULL DEFAULT ''"),
        ("artist_folded", "TEXT NOT NULL DEFAULT ''"),
        ("album_folded", "TEXT NOT NULL DEFAULT ''"),
        ("genre", "TEXT NOT NULL DEFAULT ''"),
        ("year", "INTEGER"),
    ] {
        if !has_column(connection, column) {
            connection.execute_batch(&format!(
                "ALTER TABLE local_tracks ADD COLUMN {column} {kind}"
            ))?;
        }
    }
    connection.execute_batch(
        "CREATE INDEX IF NOT EXISTS local_tracks_path_nocase ON local_tracks(path COLLATE NOCASE);",
    )?;
    if library_version(connection) < SCHEMA_VERSION {
        backfill_folded(connection)?;
        connection.execute(
            "INSERT INTO library_meta (key, value) VALUES ('schema', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [SCHEMA_VERSION],
        )?;
    }
    Ok(())
}

fn backfill_folded(connection: &Connection) -> Result<()> {
    let rows: Vec<(String, String)> = {
        let mut statement = connection.prepare(
            "SELECT id, payload FROM local_tracks
             WHERE title_folded = '' OR artist_folded = '' OR album_folded = ''",
        )?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.flatten().collect()
    };
    for (id, payload) in rows {
        if let Ok(track) = serde_json::from_str::<Track>(&payload) {
            connection.execute(
                "UPDATE local_tracks SET title_folded = ?2, artist_folded = ?3, album_folded = ?4
                 WHERE id = ?1",
                rusqlite::params![
                    id,
                    fold(&track.title),
                    fold(&track.artist),
                    fold(&track.album)
                ],
            )?;
        }
    }
    Ok(())
}

fn stamp(path: &Path) -> Option<(i64, i64)> {
    let metadata = std::fs::metadata(path).ok()?;
    let modified_ms = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0);
    Some((metadata.len() as i64, modified_ms))
}

fn stored_stamp(connection: &Connection, path: &Path) -> Option<(i64, i64)> {
    connection
        .query_row(
            "SELECT size, modified_ms FROM local_tracks WHERE path = ?1 COLLATE NOCASE LIMIT 1",
            [path.to_string_lossy().to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .ok()
}

fn is_known(connection: &Connection, id: &str) -> bool {
    connection
        .query_row("SELECT 1 FROM local_tracks WHERE id = ?1", [id], |_| Ok(()))
        .is_ok()
}

fn upsert(
    connection: &Connection,
    path: &Path,
    size: i64,
    modified_ms: i64,
    track: &Track,
    genre: &str,
    year: Option<i64>,
) -> Result<()> {
    connection.execute(
        "INSERT INTO local_tracks
             (id, path, payload, added_at, size, modified_ms, title_folded, artist_folded, album_folded, genre, year)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(id) DO UPDATE SET
             path = excluded.path,
             payload = excluded.payload,
             size = excluded.size,
             modified_ms = excluded.modified_ms,
             title_folded = excluded.title_folded,
             artist_folded = excluded.artist_folded,
             album_folded = excluded.album_folded,
             genre = excluded.genre,
             year = excluded.year",
        rusqlite::params![
            track.id,
            path.to_string_lossy().to_string(),
            serde_json::to_string(track)?,
            crate::state::now_ms(),
            size,
            modified_ms,
            fold(&track.title),
            fold(&track.artist),
            fold(&track.album),
            fold(genre),
            year
        ],
    )?;
    Ok(())
}

type Probed = (Track, String, Option<i64>);

fn index_paths(
    connection: &Connection,
    paths: &[PathBuf],
    stat: &mut dyn FnMut(&Path) -> Option<(i64, i64)>,
    read: &mut dyn FnMut(&Path) -> Option<Probed>,
) -> Result<IndexCounts> {
    let mut counts = IndexCounts::default();
    for path in paths {
        let Some((size, modified_ms)) = stat(path) else {
            continue;
        };
        if stored_stamp(connection, path) == Some((size, modified_ms)) {
            counts.unchanged += 1;
            continue;
        }
        let Some((track, genre, year)) = read(path) else {
            continue;
        };
        let is_new = !is_known(connection, &track.id);
        upsert(connection, path, size, modified_ms, &track, &genre, year)?;
        counts.indexed += 1;
        counts.touched.push(track.id.clone());
        if is_new {
            counts.added.push(track);
        }
    }
    Ok(counts)
}

fn prune_under(
    connection: &Connection,
    root: &Path,
    seen: &HashSet<String>,
) -> Result<Vec<String>> {
    let rows: Vec<(String, String)> = {
        let mut statement = connection.prepare("SELECT id, path FROM local_tracks")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.flatten().collect()
    };
    let mut removed = Vec::new();
    for (id, path) in rows {
        if !under_root(&path, root) || seen.contains(&path.to_lowercase()) {
            continue;
        }
        connection.execute("DELETE FROM local_tracks WHERE id = ?1", [&id])?;
        removed.push(id);
    }
    Ok(removed)
}

pub fn scan_root(state: &AppState, root: &Path) -> Result<ScanSummary> {
    if !root.is_dir() {
        return Err(AppError::InvalidInput(
            "the library folder is not available right now".into(),
        ));
    }
    let mut connection = state.db()?;
    let transaction = connection.transaction()?;
    migrate(&transaction)?;
    let mut files = Vec::new();
    local::collect(root, 0, &mut files);
    let seen: HashSet<String> = files
        .iter()
        .map(|path| path.to_string_lossy().to_lowercase())
        .collect();
    let mut stat = stamp;
    let mut read = |path: &Path| local::read_probed(state, path);
    let counts = index_paths(&transaction, &files, &mut stat, &mut read)?;
    let removed = prune_under(&transaction, root, &seen)?;
    crate::playlists::smart::apply_changes(&transaction, &counts.touched, &removed)?;
    transaction.commit()?;
    tracing::info!(
        indexed = counts.indexed,
        unchanged = counts.unchanged,
        added = counts.added.len(),
        removed = removed.len(),
        root = %root.display(),
        "library scanned"
    );
    Ok(ScanSummary {
        indexed: files.len(),
        added: counts.added,
        removed,
    })
}

#[derive(Debug, PartialEq, Eq)]
enum Job {
    Index(PathBuf),
    Move(PathBuf, PathBuf),
    Drop(PathBuf),
    DropTree(PathBuf),
}

fn plan(events: &[(EventKind, Vec<PathBuf>)]) -> Vec<Job> {
    let mut jobs = Vec::new();
    for (kind, paths) in events {
        match kind {
            EventKind::Modify(ModifyKind::Name(RenameMode::Both)) if paths.len() >= 2 => {
                jobs.push(Job::Move(paths[0].clone(), paths[1].clone()));
            }
            EventKind::Modify(ModifyKind::Name(RenameMode::From)) => {
                jobs.extend(paths.first().cloned().map(Job::Drop));
            }
            EventKind::Modify(ModifyKind::Name(RenameMode::To)) => {
                jobs.extend(paths.first().cloned().map(Job::Index));
            }
            EventKind::Remove(_) => {
                if let Some(path) = paths.first() {
                    let job = if path.extension().is_some() {
                        Job::Drop(path.clone())
                    } else {
                        Job::DropTree(path.clone())
                    };
                    jobs.push(job);
                }
            }
            EventKind::Create(_) | EventKind::Modify(_) => {
                jobs.extend(paths.iter().cloned().map(Job::Index));
            }
            _ => {}
        }
    }
    jobs
}

fn move_row(connection: &Connection, from: &Path, to: &Path) -> Result<usize> {
    Ok(connection.execute(
        "UPDATE local_tracks SET path = ?2 WHERE path = ?1 COLLATE NOCASE",
        rusqlite::params![
            from.to_string_lossy().to_string(),
            to.to_string_lossy().to_string()
        ],
    )?)
}

fn drop_path(connection: &Connection, path: &Path) -> Result<Vec<String>> {
    let ids: Vec<String> = {
        let mut statement =
            connection.prepare("SELECT id FROM local_tracks WHERE path = ?1 COLLATE NOCASE")?;
        let rows = statement.query_map([path.to_string_lossy().to_string()], |row| {
            row.get::<_, String>(0)
        })?;
        rows.flatten().collect()
    };
    for id in &ids {
        connection.execute("DELETE FROM local_tracks WHERE id = ?1", [id])?;
    }
    Ok(ids)
}

fn drop_tree(connection: &Connection, root: &Path) -> Result<Vec<String>> {
    let rows: Vec<(String, String)> = {
        let mut statement = connection.prepare("SELECT id, path FROM local_tracks")?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.flatten().collect()
    };
    let mut removed = Vec::new();
    for (id, path) in rows {
        if !under_root(&path, root) {
            continue;
        }
        connection.execute("DELETE FROM local_tracks WHERE id = ?1", [&id])?;
        removed.push(id);
    }
    Ok(removed)
}

fn apply_plan(
    connection: &Connection,
    jobs: &[Job],
    stat: &mut dyn FnMut(&Path) -> Option<(i64, i64)>,
    read: &mut dyn FnMut(&Path) -> Option<Probed>,
    walk: &mut dyn FnMut(&Path, &mut Vec<PathBuf>),
) -> Result<IndexCounts> {
    let mut counts = IndexCounts::default();
    for job in jobs {
        match job {
            Job::Move(from, to) => counts.moved += move_row(connection, from, to)?,
            Job::Drop(path) => counts.removed.extend(drop_path(connection, path)?),
            Job::DropTree(path) => counts.removed.extend(drop_tree(connection, path)?),
            Job::Index(path) => {
                let mut files = Vec::new();
                if path.is_dir() {
                    walk(path, &mut files);
                } else {
                    files.push(path.clone());
                }
                let here = index_paths(connection, &files, stat, read)?;
                counts.indexed += here.indexed;
                counts.unchanged += here.unchanged;
                counts.added.extend(here.added);
                counts.touched.extend(here.touched);
            }
        }
    }
    Ok(counts)
}

fn total(connection: &Connection) -> usize {
    connection
        .query_row("SELECT COUNT(*) FROM local_tracks", [], |row| {
            row.get::<_, i64>(0)
        })
        .unwrap_or(0)
        .max(0) as usize
}

fn apply_events(state: &AppState, events: &[(EventKind, Vec<PathBuf>)]) -> Result<IndexCounts> {
    let jobs = plan(events);
    if jobs.is_empty() {
        return Ok(IndexCounts::default());
    }
    let mut connection = state.db()?;
    let transaction = connection.transaction()?;
    migrate(&transaction)?;
    let mut stat = stamp;
    let mut read = |path: &Path| local::read_probed(state, path);
    let mut walk = |path: &Path, out: &mut Vec<PathBuf>| local::collect(path, 0, out);
    let counts = apply_plan(&transaction, &jobs, &mut stat, &mut read, &mut walk)?;
    crate::playlists::smart::apply_changes(&transaction, &counts.touched, &counts.removed)?;
    transaction.commit()?;
    tracing::info!(
        indexed = counts.indexed,
        unchanged = counts.unchanged,
        changed = counts.changed(),
        removed = counts.removed.len(),
        moved = counts.moved,
        "library watcher applied a batch"
    );
    Ok(counts)
}

pub fn watch(app: &AppHandle, state: Arc<AppState>, root: PathBuf) -> Result<()> {
    let (sender, receiver) = mpsc::channel::<notify::Event>();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if let Ok(event) = event {
            if event.kind.is_access() {
                return;
            }
            let _ = sender.send(event);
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
            Ok(event) => {
                let mut batch = vec![(event.kind, event.paths)];
                std::thread::sleep(DEBOUNCE);
                while let Ok(event) = receiver.try_recv() {
                    batch.push((event.kind, event.paths));
                }
                let state = app.state::<Arc<AppState>>().inner().clone();
                match apply_events(&state, &batch) {
                    Ok(counts) => {
                        if counts.changed() {
                            let change = LibraryChange {
                                tracks: state
                                    .db()
                                    .map(|connection| total(&connection))
                                    .unwrap_or_default(),
                                added: counts.added,
                                removed: counts.removed,
                            };
                            crate::events::emit(&app, crate::events::Event::LibraryChanged(change));
                        }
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

fn rank_in(connection: &Connection, needle: &str, limit: usize) -> Result<Vec<Track>> {
    let rows: Vec<(String, String, String, String)> = {
        let mut statement = connection
            .prepare("SELECT id, title_folded, artist_folded, album_folded FROM local_tracks")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
        rows.flatten().collect()
    };
    let mut scored: Vec<(i32, String)> = rows
        .into_iter()
        .filter_map(|(id, title, artist, album)| {
            track_score(&title, &artist, &album, needle).map(|score| (score, id))
        })
        .collect();
    scored.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
    scored.truncate(limit);
    let mut statement = connection.prepare("SELECT payload FROM local_tracks WHERE id = ?1")?;
    Ok(scored
        .into_iter()
        .filter_map(|(_, id)| {
            statement
                .query_row([id], |row| row.get::<_, String>(0))
                .ok()
        })
        .filter_map(|payload| serde_json::from_str::<Track>(&payload).ok())
        .collect())
}

pub fn search(state: &AppState, query: &str) -> Vec<Track> {
    let needle = fold(query.trim());
    if needle.is_empty() {
        return Vec::new();
    }
    let Ok(connection) = state.db() else {
        return Vec::new();
    };
    let _ = migrate(&connection);
    rank_in(&connection, &needle, SEARCH_LIMIT).unwrap_or_default()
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
    crate::events::emit(&app, crate::events::Event::LibraryChanged(summary.change()));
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
    use crate::contract::SourceId;
    use std::fs;
    use std::time::Instant;

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "noxglow-lib-{name}-{}-{}",
            std::process::id(),
            crate::state::now_ms()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temp dir");
        path
    }

    fn memory() -> Connection {
        let connection = Connection::open_in_memory().expect("db");
        migrate(&connection).expect("migrate");
        connection
    }

    fn track(id: &str, title: &str, artist: &str, album: &str) -> Track {
        Track {
            id: id.into(),
            source: SourceId::Local,
            title: title.into(),
            artist: artist.into(),
            album: album.into(),
            artwork_url: None,
            duration_ms: 1000,
            explicit: false,
        }
    }

    fn insert(connection: &Connection, id: &str, title: &str, artist: &str, album: &str) {
        let track = track(id, title, artist, album);
        upsert(
            connection,
            Path::new(&format!("C:/music/{id}.flac")),
            10,
            20,
            &track,
            "pop",
            Some(2001),
        )
        .expect("upsert");
    }

    #[test]
    fn paths_under_root_are_detected() {
        let root = Path::new("C:/music");
        assert!(under_root("C:/music/album/song.mp3", root));
        assert!(!under_root("C:/other/song.mp3", root));
    }

    #[test]
    fn folding_ignores_case_and_accents() {
        assert_eq!(fold("Ñandú Nublado"), "nandu nublado");
        assert_eq!(fold("ČAJ"), "čaj");
    }

    #[test]
    fn fuzzy_search_walks_a_short_needle_through_the_title() {
        let score = fuzzy_score("blackbird", "blkbrd").expect("subsequence");
        assert!(score > 0);
        assert!(fuzzy_score("blackbird", "zzz").is_none());
        assert!(
            fuzzy_score("blackbird", "black").expect("prefix")
                > fuzzy_score("blackbird", "blkbrd").expect("subsequence")
        );
    }

    #[test]
    fn a_tighter_match_scores_higher() {
        let exact = fuzzy_score("blackbird", "blackbird").expect("exact");
        let prefix = fuzzy_score("blackbird", "black").expect("prefix");
        let inside = fuzzy_score("a blackbird song", "blackbird").expect("inside");
        assert!(exact > prefix && prefix > inside);
    }

    #[test]
    fn search_ranks_a_title_hit_above_an_album_hit() {
        let connection = memory();
        insert(&connection, "local:1", "Midnight city", "M83", "Hurry up");
        insert(
            &connection,
            "local:2",
            "Something else",
            "Other",
            "Midnight city",
        );
        let hits = rank_in(&connection, &fold("midnight"), 10).expect("search");
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].id, "local:1");
    }

    #[test]
    fn search_finds_a_misspelled_title_by_fragments() {
        let connection = memory();
        insert(
            &connection,
            "local:1",
            "Bohemian Rhapsody",
            "Queen",
            "A night at the opera",
        );
        insert(
            &connection,
            "local:2",
            "Under pressure",
            "Queen",
            "Hot space",
        );
        let hits = rank_in(&connection, &fold("bhmn rhp"), 10).expect("search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, "local:1");
    }

    #[test]
    fn search_matches_the_artist_and_the_album() {
        let connection = memory();
        insert(&connection, "local:1", "One", "U2", "Achtung baby");
        let by_artist = rank_in(&connection, &fold("u2"), 10).expect("artist");
        let by_album = rank_in(&connection, &fold("achtung"), 10).expect("album");
        assert_eq!(by_artist[0].id, "local:1");
        assert_eq!(by_album[0].id, "local:1");
        assert!(rank_in(&connection, "", 10).expect("empty").is_empty());
    }

    #[test]
    fn the_migration_adds_the_columns_to_an_old_table() {
        let connection = Connection::open_in_memory().expect("db");
        connection
            .execute_batch(
                "CREATE TABLE local_tracks (
                    id TEXT PRIMARY KEY,
                    path TEXT NOT NULL,
                    payload TEXT NOT NULL,
                    added_at INTEGER NOT NULL
                );",
            )
            .expect("old schema");
        connection
            .execute(
                "INSERT INTO local_tracks (id, path, payload, added_at) VALUES (?1, ?2, ?3, 0)",
                rusqlite::params![
                    "local:old",
                    "C:/music/old.flac",
                    serde_json::to_string(&track("local:old", "Old song", "Artist", "Album"))
                        .expect("json")
                ],
            )
            .expect("row");
        migrate(&connection).expect("migrate");
        for column in [
            "size",
            "modified_ms",
            "title_folded",
            "artist_folded",
            "album_folded",
        ] {
            assert!(has_column(&connection, column), "{column} missing");
        }
        assert_eq!(library_version(&connection), SCHEMA_VERSION);
        let folded: String = connection
            .query_row(
                "SELECT title_folded FROM local_tracks WHERE id = 'local:old'",
                [],
                |row| row.get(0),
            )
            .expect("folded");
        assert_eq!(folded, "old song");
    }

    #[test]
    fn a_second_pass_reads_no_tags_again() {
        let connection = memory();
        let paths = vec![
            PathBuf::from("C:/music/a.flac"),
            PathBuf::from("C:/music/b.flac"),
            PathBuf::from("C:/music/c.flac"),
        ];
        use std::cell::Cell;

        let reads = Cell::new(0usize);
        let mut stat = |_path: &Path| Some((100, 5));
        let mut read = |path: &Path| {
            reads.set(reads.get() + 1);
            Some((
                track(
                    &format!("local:{}", path.display()),
                    "Song",
                    "Artist",
                    "Album",
                ),
                String::new(),
                None,
            ))
        };
        let first = index_paths(&connection, &paths, &mut stat, &mut read).expect("first");
        assert_eq!(first.indexed, 3);
        assert_eq!(first.added.len(), 3);
        assert_eq!(reads.get(), 3);
        let before = reads.get();
        let second = index_paths(&connection, &paths, &mut stat, &mut read).expect("second");
        assert_eq!(second.indexed, 0);
        assert_eq!(second.unchanged, 3);
        assert_eq!(reads.get(), before);
    }

    #[test]
    fn a_touched_file_is_read_again() {
        let connection = memory();
        let path = PathBuf::from("C:/music/a.flac");
        use std::cell::Cell;

        let size = Cell::new(10i64);
        let reads = Cell::new(0usize);
        let mut stat = |_path: &Path| Some((size.get(), size.get()));
        let mut read = |_path: &Path| {
            reads.set(reads.get() + 1);
            Some((
                track("local:a", "Song", "Artist", "Album"),
                String::new(),
                None,
            ))
        };
        index_paths(
            &connection,
            std::slice::from_ref(&path),
            &mut stat,
            &mut read,
        )
        .expect("first");
        size.set(99);
        let counts = index_paths(&connection, &[path], &mut stat, &mut read).expect("second");
        assert_eq!(reads.get(), 2);
        assert_eq!(counts.indexed, 1);
        assert!(counts.added.is_empty());
    }

    #[test]
    fn a_moved_file_keeps_its_row() {
        let connection = memory();
        let from = PathBuf::from("C:/music/a.flac");
        let to = PathBuf::from("C:/music/album/a.flac");
        let mut stat = |path: &Path| {
            if path == Path::new("C:/music/a.flac") {
                Some((10, 20))
            } else {
                None
            }
        };
        let mut read = |_path: &Path| {
            Some((
                track("local:a", "Song", "Artist", "Album"),
                String::new(),
                None,
            ))
        };
        index_paths(
            &connection,
            std::slice::from_ref(&from),
            &mut stat,
            &mut read,
        )
        .expect("index");
        let jobs = plan(&[(
            EventKind::Modify(ModifyKind::Name(RenameMode::Both)),
            vec![from.clone(), to.clone()],
        )]);
        assert_eq!(jobs, vec![Job::Move(from.clone(), to.clone())]);
        let mut walk = |_path: &Path, _out: &mut Vec<PathBuf>| {};
        let counts = apply_plan(&connection, &jobs, &mut stat, &mut read, &mut walk).expect("move");
        assert_eq!(counts.moved, 1);
        assert_eq!(stored_stamp(&connection, &to), Some((10, 20)));
        assert_eq!(stored_stamp(&connection, &from), None);
    }

    #[test]
    fn a_rename_that_arrives_in_two_events_is_handled() {
        let jobs = plan(&[
            (
                EventKind::Modify(ModifyKind::Name(RenameMode::From)),
                vec![PathBuf::from("C:/music/a.flac")],
            ),
            (
                EventKind::Modify(ModifyKind::Name(RenameMode::To)),
                vec![PathBuf::from("C:/music/b.flac")],
            ),
        ]);
        assert_eq!(
            jobs,
            vec![
                Job::Drop(PathBuf::from("C:/music/a.flac")),
                Job::Index(PathBuf::from("C:/music/b.flac")),
            ]
        );
    }

    #[test]
    fn a_removed_folder_drops_its_rows() {
        let connection = memory();
        let root = Path::new("C:/music/album");
        for id in ["local:a", "local:b"] {
            upsert(
                &connection,
                &root.join(format!("{id}.flac")),
                1,
                1,
                &track(id, "Song", "Artist", "Album"),
                "pop",
                Some(1999),
            )
            .expect("insert");
        }
        upsert(
            &connection,
            Path::new("C:/music/other/c.flac"),
            1,
            1,
            &track("local:c", "Song", "Artist", "Album"),
            "pop",
            Some(1999),
        )
        .expect("insert");
        let removed = drop_tree(&connection, root).expect("drop");
        assert_eq!(removed.len(), 2);
        assert_eq!(total(&connection), 1);
    }

    #[test]
    fn deleting_one_file_only_drops_that_row() {
        let connection = memory();
        insert(&connection, "local:a", "Song", "Artist", "Album");
        insert(&connection, "local:b", "Song", "Artist", "Album");
        let removed = drop_path(&connection, Path::new("C:/music/local:a.flac")).expect("drop");
        assert_eq!(removed, vec!["local:a".to_string()]);
        assert_eq!(total(&connection), 1);
    }

    #[test]
    fn a_create_event_asks_for_one_file() {
        let jobs = plan(&[(
            EventKind::Create(notify::event::CreateKind::File),
            vec![PathBuf::from("C:/music/new.flac")],
        )]);
        assert_eq!(jobs, vec![Job::Index(PathBuf::from("C:/music/new.flac"))]);
    }

    #[test]
    fn a_remove_event_without_an_extension_drops_a_tree() {
        let jobs = plan(&[(
            EventKind::Remove(notify::event::RemoveKind::Folder),
            vec![PathBuf::from("C:/music/album")],
        )]);
        assert_eq!(jobs, vec![Job::DropTree(PathBuf::from("C:/music/album"))]);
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
            (
                "local:kept",
                root.join("kept.mp3").to_string_lossy().to_string(),
            ),
        ] {
            connection
                .execute(
                    "INSERT INTO local_tracks
                         (id, path, payload, added_at, size, modified_ms, title_folded, artist_folded, album_folded)
                     VALUES (?1, ?2, ?3, 0, 0, 0, '', '', '')",
                    rusqlite::params![id, path, "{}"],
                )
                .expect("insert");
        }
        let mut seen = HashSet::new();
        seen.insert(root.join("kept.mp3").to_string_lossy().to_lowercase());
        let removed = prune_under(&connection, &root, &seen).expect("prune");
        assert_eq!(removed, vec!["local:gone".to_string()]);
        assert!(!is_known(&connection, "local:gone"));
        assert!(is_known(&connection, "local:outside"));
        assert!(is_known(&connection, "local:kept"));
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
        let change = summary.change();
        assert_eq!(change.tracks, 3);
        assert_eq!(change.removed[0], "local:gone");
        assert!(change.added.is_empty());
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

    #[test]
    fn the_load_test_stays_inside_its_budgets() {
        const TRACKS: usize = 50_000;
        const SEARCHES: usize = 100;
        const READS: usize = 1_000;
        const INDEX_SECONDS: f64 = 30.0;
        const SEARCH_SECONDS: f64 = 45.0;
        const READ_SECONDS: f64 = 3.0;
        const MEMORY_MIB: f64 = 256.0;

        let connection = memory();
        let root = Path::new("C:/music");
        let paths: Vec<PathBuf> = (0..TRACKS)
            .map(|index| {
                root.join(format!(
                    "artist {:03}/album {:03}/track {index:05}.flac",
                    index % 400,
                    index % 40
                ))
            })
            .collect();
        let stamps: Vec<(i64, i64)> = (0..TRACKS)
            .map(|index| (4_000_000 + index as i64, 1_700_000_000_000))
            .collect();
        use std::cell::Cell;
        let cursor = Cell::new(0usize);
        let mut stat = |_path: &Path| {
            let index = cursor.get();
            let value = *stamps.get(index)?;
            cursor.set(index + 1);
            Some(value)
        };
        let mut read = |path: &Path| {
            let name = path
                .file_stem()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_default();
            Some((
                Track {
                    id: format!("local:{name}"),
                    source: SourceId::Local,
                    title: name,
                    artist: "Load test".into(),
                    album: "Album".into(),
                    artwork_url: None,
                    duration_ms: 180_000,
                    explicit: false,
                },
                "rock".into(),
                Some(2001),
            ))
        };

        let baseline = crate::mem::live_bytes();
        let started = Instant::now();
        let transaction = connection.unchecked_transaction().expect("transaction");
        let counts = index_paths(&transaction, &paths, &mut stat, &mut read).expect("index");
        transaction.commit().expect("commit");
        let index_seconds = started.elapsed().as_secs_f64();
        assert_eq!(counts.indexed, TRACKS);
        let index_memory = crate::mem::megabytes(crate::mem::live_bytes().saturating_sub(baseline));

        let started = Instant::now();
        let mut hits = 0usize;
        for round in 0..SEARCHES {
            let needle = fold(&format!("track {round:03}"));
            hits += rank_in(&connection, &needle, 50).expect("search").len();
        }
        let search_seconds = started.elapsed().as_secs_f64();

        let started = Instant::now();
        let mut statement = connection
            .prepare("SELECT payload FROM local_tracks WHERE id = ?1")
            .expect("prepare");
        for index in 0..READS {
            let payload: String = statement
                .query_row([format!("local:track {index:05}")], |row| row.get(0))
                .expect("read");
            let track: Track = serde_json::from_str(&payload).expect("parse");
            assert_eq!(track.duration_ms, 180_000);
        }
        let read_seconds = started.elapsed().as_secs_f64();

        println!(
            "load test: index {TRACKS} tracks in {index_seconds:.2} s, {SEARCHES} searches in {:.2} s, {READS} reads in {:.3} s, index memory {index_memory:.1} MiB, peak {:.1} MiB",
            search_seconds,
            read_seconds,
            crate::mem::megabytes(crate::mem::peak_bytes())
        );
        assert!(hits > 0, "no search hit");
        assert!(
            index_seconds < INDEX_SECONDS,
            "index took {index_seconds:.2} s"
        );
        assert!(
            search_seconds < SEARCH_SECONDS,
            "searches took {search_seconds:.2} s"
        );
        assert!(
            read_seconds < READ_SECONDS,
            "reads took {read_seconds:.3} s"
        );
        assert!(
            index_memory < MEMORY_MIB,
            "index memory {index_memory:.1} MiB"
        );
    }

    #[test]
    #[ignore = "benchmark, run with --ignored --nocapture"]
    fn measure_initial_index_of_50k_tracks() {
        use std::time::Instant;

        const COUNT: usize = 50_000;
        let root = temp_root("bench-50k");
        let connection = Connection::open(root.join("noxglow.db")).expect("db");
        connection
            .execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;")
            .expect("pragmas");
        migrate(&connection).expect("migrate");

        let paths: Vec<PathBuf> = (0..COUNT)
            .map(|index| {
                root.join(format!(
                    "artist {:03}/album {:03}/track {index:05}.flac",
                    index % 400,
                    index % 40
                ))
            })
            .collect();
        let stamps: Vec<(i64, i64)> = (0..COUNT)
            .map(|index| (4_000_000 + index as i64, 1_700_000_000_000))
            .collect();
        use std::cell::Cell;

        let cursor = Cell::new(0usize);
        let reads = Cell::new(0usize);
        let mut stat = |_path: &Path| {
            let index = cursor.get();
            let value = *stamps.get(index)?;
            cursor.set(index + 1);
            Some(value)
        };
        let mut read = |path: &Path| {
            let index = reads.get();
            reads.set(index + 1);
            let name = path
                .file_stem()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_default();
            Some((
                track(
                    &format!("local:{index}"),
                    &name,
                    &format!("Artist {:03}", index % 400),
                    &format!("Album {:03}", index % 40),
                ),
                ["pop", "rock", "jazz", "ambient", "metal"][index % 5].into(),
                Some(1970 + (index % 50) as i64),
            ))
        };

        let started = Instant::now();
        let transaction = connection.unchecked_transaction().expect("transaction");
        let first = index_paths(&transaction, &paths, &mut stat, &mut read).expect("first index");
        transaction.commit().expect("commit");
        let elapsed = started.elapsed().as_secs_f64();
        assert_eq!(first.indexed, COUNT);
        assert_eq!(reads.get(), COUNT);
        println!(
            "initial index: {COUNT} tracks in {elapsed:.3} s, {:.1} us per track, {:.0} tracks per second",
            elapsed * 1e6 / COUNT as f64,
            COUNT as f64 / elapsed.max(f64::EPSILON)
        );

        cursor.set(0);
        let started = Instant::now();
        let second = index_paths(&connection, &paths, &mut stat, &mut read).expect("second pass");
        let again = started.elapsed().as_secs_f64();
        assert_eq!(second.unchanged, COUNT);
        assert_eq!(reads.get(), COUNT, "the second pass must not read tags");
        println!(
            "second pass: {COUNT} tracks in {again:.3} s, {} unchanged, no tag reads",
            second.unchanged
        );

        assert_eq!(total(&connection), COUNT);
        let started = Instant::now();
        let hits = rank_in(&connection, "track 04999", 60).expect("search");
        let search_ms = started.elapsed().as_secs_f64() * 1_000.0;
        assert!(!hits.is_empty());
        println!(
            "fuzzy search over {COUNT} tracks: {search_ms:.1} ms, {} hits",
            hits.len()
        );
        fs::remove_dir_all(&root).ok();
    }
}
