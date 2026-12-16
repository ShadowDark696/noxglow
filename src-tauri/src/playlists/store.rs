use crate::contract::{Playlist, Track};
use crate::error::Result;
use crate::state::{now_ms, AppState};
use rusqlite::Connection;
use std::path::Path;

const SCHEMA_VERSION: i32 = 1;

fn schema_version(connection: &Connection) -> i32 {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap_or(0)
}

fn has_schema(connection: &Connection) -> bool {
    connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'playlists'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|count| count > 0)
        .unwrap_or(false)
}

pub fn init(db_path: &Path) -> Result<()> {
    let connection = Connection::open(db_path)?;
    let outdated = schema_version(&connection) < SCHEMA_VERSION;
    if !crate::storage::integrity_ok(&connection) {
        tracing::warn!("database integrity check failed, starting from a fresh file");
        drop(connection);
        crate::storage::quarantine(db_path)?;
    } else if outdated && has_schema(&connection) {
        drop(connection);
        if let Err(error) = crate::storage::backup_database(db_path) {
            tracing::warn!(%error, "database backup before migration failed");
        }
    } else {
        drop(connection);
    }
    let connection = Connection::open(db_path)?;
    init_schema(&connection)?;
    if outdated {
        connection.execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION}"))?;
    }
    Ok(())
}

fn init_schema(connection: &Connection) -> Result<()> {
    connection.busy_timeout(std::time::Duration::from_secs(3))?;
    connection.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE IF NOT EXISTS playlists (
             id TEXT PRIMARY KEY,
             name TEXT NOT NULL,
             cover_url TEXT,
             created_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS playlist_tracks (
             playlist_id TEXT NOT NULL,
             position INTEGER NOT NULL,
             payload TEXT NOT NULL,
             PRIMARY KEY (playlist_id, position),
             FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE
         );
         CREATE TABLE IF NOT EXISTS likes (
             track_id TEXT PRIMARY KEY,
             created_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS history (
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             track_id TEXT NOT NULL,
             payload TEXT NOT NULL,
             played_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS local_tracks (
             id TEXT PRIMARY KEY,
             path TEXT NOT NULL,
             payload TEXT NOT NULL,
             added_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS play_history (
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             track_id TEXT NOT NULL,
             title TEXT NOT NULL,
             artist TEXT NOT NULL,
             album TEXT NOT NULL,
             source TEXT NOT NULL,
             duration_ms INTEGER NOT NULL,
             listened_ms INTEGER NOT NULL,
             started_at INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS play_history_started ON play_history(started_at);
         CREATE INDEX IF NOT EXISTS play_history_track ON play_history(track_id);
         CREATE TABLE IF NOT EXISTS track_gain (
             id TEXT PRIMARY KEY,
             gain_db REAL NOT NULL,
             measured_at INTEGER NOT NULL
         );",
    )?;
    let has_payload = connection
        .prepare("SELECT payload FROM likes LIMIT 0")
        .is_ok();
    if !has_payload {
        connection.execute_batch("ALTER TABLE likes ADD COLUMN payload TEXT")?;
    }
    Ok(())
}

pub fn list(state: &AppState) -> Result<Vec<Playlist>> {
    list_in(&state.db()?)
}

fn list_in(connection: &Connection) -> Result<Vec<Playlist>> {
    let mut statement =
        connection.prepare("SELECT id, name, cover_url FROM playlists ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    let mut playlists = Vec::new();
    for row in rows {
        let (id, name, cover_url) = row?;
        let tracks = tracks_in(connection, &id)?;
        playlists.push(Playlist {
            read_only: id.starts_with("web:"),
            id,
            name,
            tracks,
            cover_url,
        });
    }
    Ok(playlists)
}

fn ensure_writable(id: &str) -> Result<()> {
    if id.starts_with("web:") {
        return Err(crate::error::AppError::InvalidInput(
            "this playlist belongs to the browser and is read only".into(),
        ));
    }
    Ok(())
}

pub fn save(state: &AppState, playlist: &Playlist) -> Result<Vec<Playlist>> {
    ensure_writable(&playlist.id)?;
    let mut connection = state.db()?;
    save_in(&mut connection, playlist)?;
    list_in(&connection)
}

fn save_in(connection: &mut Connection, playlist: &Playlist) -> Result<()> {
    let transaction = connection.transaction()?;
    transaction.execute(
        "INSERT INTO playlists (id, name, cover_url, created_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, cover_url = excluded.cover_url",
        rusqlite::params![playlist.id, playlist.name, playlist.cover_url, now_ms()],
    )?;
    transaction.execute(
        "DELETE FROM playlist_tracks WHERE playlist_id = ?1",
        [&playlist.id],
    )?;
    for (index, track) in playlist.tracks.iter().enumerate() {
        transaction.execute(
            "INSERT INTO playlist_tracks (playlist_id, position, payload) VALUES (?1, ?2, ?3)",
            rusqlite::params![playlist.id, index as i64, serde_json::to_string(track)?],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

pub fn delete(state: &AppState, id: &str) -> Result<Vec<Playlist>> {
    ensure_writable(id)?;
    let connection = state.db()?;
    delete_in(&connection, id)?;
    list_in(&connection)
}

fn delete_in(connection: &Connection, id: &str) -> Result<()> {
    connection.execute("DELETE FROM playlists WHERE id = ?1", [id])?;
    connection.execute("DELETE FROM playlist_tracks WHERE playlist_id = ?1", [id])?;
    Ok(())
}

pub fn set_liked(state: &AppState, track: &Track, liked: bool) -> Result<()> {
    let connection = state.db()?;
    if liked {
        connection.execute(
            "INSERT INTO likes (track_id, created_at, payload) VALUES (?1, ?2, ?3)
             ON CONFLICT(track_id) DO UPDATE SET payload = excluded.payload",
            rusqlite::params![track.id, now_ms(), serde_json::to_string(track)?],
        )?;
    } else {
        connection.execute("DELETE FROM likes WHERE track_id = ?1", [&track.id])?;
    }
    Ok(())
}

pub fn is_liked(state: &AppState, track_id: &str) -> bool {
    state.db().is_ok_and(|connection| {
        connection
            .query_row(
                "SELECT 1 FROM likes WHERE track_id = ?1",
                [track_id],
                |_| Ok(()),
            )
            .is_ok()
    })
}

pub fn liked_tracks(state: &AppState) -> Result<Vec<Track>> {
    let connection = state.db()?;
    let mut statement = connection
        .prepare("SELECT payload FROM likes WHERE payload IS NOT NULL ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut tracks = Vec::new();
    for row in rows {
        if let Ok(track) = serde_json::from_str::<Track>(&row?) {
            tracks.push(track);
        }
    }
    Ok(tracks)
}

fn tracks_in(connection: &Connection, playlist_id: &str) -> Result<Vec<Track>> {
    let mut statement = connection.prepare(
        "SELECT payload FROM playlist_tracks WHERE playlist_id = ?1 ORDER BY position ASC",
    )?;
    let rows = statement.query_map([playlist_id], |row| row.get::<_, String>(0))?;
    let mut tracks = Vec::new();
    for row in rows {
        let payload = row?;
        if let Ok(track) = serde_json::from_str::<Track>(&payload) {
            tracks.push(track);
        }
    }
    Ok(tracks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::SourceId;

    fn memory() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        init_schema(&connection).unwrap();
        connection
    }

    #[test]
    fn web_playlists_are_read_only() {
        assert!(ensure_writable("web:ytmusic:PL1").is_err());
        assert!(ensure_writable("local:mine").is_ok());
    }

    fn playlist(id: &str, titles: &[&str]) -> Playlist {
        Playlist {
            id: id.into(),
            name: format!("Playlist {id}"),
            cover_url: None,
            read_only: false,
            tracks: titles
                .iter()
                .map(|title| Track {
                    id: format!("local:{title}"),
                    source: SourceId::Local,
                    title: (*title).into(),
                    artist: "Artist".into(),
                    album: String::new(),
                    artwork_url: None,
                    duration_ms: 1000,
                    explicit: false,
                })
                .collect(),
        }
    }

    #[test]
    fn saves_and_lists_roundtrip() {
        let mut connection = memory();
        save_in(&mut connection, &playlist("a", &["one", "two"])).unwrap();
        let playlists = list_in(&connection).unwrap();
        assert_eq!(playlists.len(), 1);
        assert_eq!(playlists[0].tracks.len(), 2);
        assert_eq!(playlists[0].tracks[1].title, "two");
    }

    #[test]
    fn save_replaces_tracks() {
        let mut connection = memory();
        save_in(&mut connection, &playlist("a", &["one", "two"])).unwrap();
        save_in(&mut connection, &playlist("a", &["three"])).unwrap();
        let playlists = list_in(&connection).unwrap();
        assert_eq!(playlists[0].tracks.len(), 1);
        assert_eq!(playlists[0].tracks[0].title, "three");
    }

    #[test]
    fn delete_removes_playlist_and_tracks() {
        let mut connection = memory();
        save_in(&mut connection, &playlist("a", &["one"])).unwrap();
        delete_in(&connection, "a").unwrap();
        assert!(list_in(&connection).unwrap().is_empty());
        assert!(tracks_in(&connection, "a").unwrap().is_empty());
    }

    #[test]
    fn the_schema_can_be_created_twice() {
        let connection = memory();
        init_schema(&connection).expect("second time");
        assert!(has_schema(&connection));
    }

    #[test]
    fn a_new_database_has_no_version_and_no_schema() {
        let connection = Connection::open_in_memory().expect("memory");
        assert_eq!(schema_version(&connection), 0);
        assert!(!has_schema(&connection));
    }

    #[test]
    fn the_version_is_read_back() {
        let connection = memory();
        connection
            .execute_batch(&format!("PRAGMA user_version = {SCHEMA_VERSION}"))
            .expect("version");
        assert_eq!(schema_version(&connection), SCHEMA_VERSION);
    }

    #[test]
    fn newer_playlists_come_first() {
        let mut connection = memory();
        save_in(&mut connection, &playlist("old", &["one"])).unwrap();
        save_in(&mut connection, &playlist("new", &["two"])).unwrap();
        connection
            .execute(
                "UPDATE playlists SET created_at = CASE id WHEN 'old' THEN 10 ELSE 20 END",
                [],
            )
            .unwrap();
        let ids: Vec<String> = list_in(&connection)
            .unwrap()
            .into_iter()
            .map(|entry| entry.id)
            .collect();
        assert_eq!(ids, ["new", "old"]);
    }

    #[test]
    fn a_broken_track_payload_is_skipped() {
        let mut connection = memory();
        save_in(&mut connection, &playlist("a", &["one"])).unwrap();
        connection
            .execute(
                "INSERT INTO playlist_tracks (playlist_id, position, payload) VALUES ('a', 99, 'not json')",
                [],
            )
            .unwrap();
        let tracks = tracks_in(&connection, "a").unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "one");
    }

    #[test]
    fn deleting_an_unknown_playlist_does_nothing() {
        let connection = memory();
        delete_in(&connection, "never-there").expect("noop");
        assert!(list_in(&connection).unwrap().is_empty());
    }

    #[test]
    fn web_playlists_are_listed_as_read_only() {
        let connection = memory();
        let mut web = playlist("web:ytmusic:PL1", &["one"]);
        web.read_only = true;
        connection
            .execute(
                "INSERT INTO playlists (id, name, cover_url, created_at) VALUES (?1, ?2, NULL, 1)",
                rusqlite::params![web.id, web.name],
            )
            .unwrap();
        let listed = list_in(&connection).unwrap();
        assert!(listed[0].read_only);
        assert!(ensure_writable(&listed[0].id).is_err());
    }

    #[test]
    fn a_playlist_without_tracks_lists_empty() {
        let mut connection = memory();
        save_in(&mut connection, &playlist("a", &[])).unwrap();
        let listed = list_in(&connection).unwrap();
        assert_eq!(listed.len(), 1);
        assert!(listed[0].tracks.is_empty());
    }
}
