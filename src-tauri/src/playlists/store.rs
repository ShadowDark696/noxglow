use crate::contract::{Playlist, Track};
use crate::error::Result;
use crate::state::{now_ms, AppState};
use std::path::Path;

pub fn init(db_path: &Path) -> Result<()> {
    let connection = rusqlite::Connection::open(db_path)?;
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
         CREATE TABLE IF NOT EXISTS local_tracks (
             id TEXT PRIMARY KEY,
             path TEXT NOT NULL,
             payload TEXT NOT NULL,
             added_at INTEGER NOT NULL
         );",
    )?;
    Ok(())
}

pub fn list(state: &AppState) -> Result<Vec<Playlist>> {
    let connection = state.db()?;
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
        let tracks = tracks_for(state, &id).unwrap_or_default();
        playlists.push(Playlist {
            id,
            name,
            tracks,
            cover_url,
        });
    }
    Ok(playlists)
}

pub fn save(state: &AppState, playlist: &Playlist) -> Result<Vec<Playlist>> {
    let mut connection = state.db()?;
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
    list(state)
}

pub fn delete(state: &AppState, id: &str) -> Result<Vec<Playlist>> {
    let connection = state.db()?;
    connection.execute("DELETE FROM playlists WHERE id = ?1", [id])?;
    connection.execute("DELETE FROM playlist_tracks WHERE playlist_id = ?1", [id])?;
    list(state)
}

pub fn like(state: &AppState, track_id: &str) -> Result<()> {
    let connection = state.db()?;
    connection.execute(
        "INSERT OR IGNORE INTO likes (track_id, created_at) VALUES (?1, ?2)",
        rusqlite::params![track_id, now_ms()],
    )?;
    Ok(())
}

pub fn tracks_for(state: &AppState, playlist_id: &str) -> Result<Vec<Track>> {
    let connection = state.db()?;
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
