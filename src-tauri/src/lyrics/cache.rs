use crate::contract::Lyrics;
use crate::error::Result;
use crate::state::{now_ms, AppState};
use std::path::Path;

pub fn init(db_path: &Path) -> Result<()> {
    let connection = rusqlite::Connection::open(db_path)?;
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS lyrics_cache (
            key TEXT PRIMARY KEY,
            payload TEXT NOT NULL,
            fetched_at INTEGER NOT NULL
        );",
    )?;
    Ok(())
}

pub fn get(state: &AppState, key: &str) -> Option<Lyrics> {
    let connection = state.db().ok()?;
    let mut statement = connection
        .prepare("SELECT payload FROM lyrics_cache WHERE key = ?1")
        .ok()?;
    let payload: String = statement.query_row([key], |row| row.get(0)).ok()?;
    serde_json::from_str(&payload).ok()
}

pub fn put(state: &AppState, key: &str, lyrics: &Lyrics) -> Result<()> {
    let connection = state.db()?;
    let payload = serde_json::to_string(lyrics)?;
    connection.execute(
        "INSERT INTO lyrics_cache (key, payload, fetched_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET payload = excluded.payload, fetched_at = excluded.fetched_at",
        rusqlite::params![key, payload, now_ms()],
    )?;
    Ok(())
}

pub fn key_for(artist: &str, title: &str, duration_ms: u64) -> String {
    format!(
        "v3|{}|{}|{}",
        artist.trim().to_ascii_lowercase(),
        title.trim().to_ascii_lowercase(),
        duration_ms / 1000
    )
}
