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
        "v8|{}|{}|{}",
        artist.trim().to_ascii_lowercase(),
        title.trim().to_ascii_lowercase(),
        duration_ms / 1000
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_is_case_and_space_insensitive() {
        assert_eq!(
            key_for(" Aurora ", "Runaway", 123_000),
            key_for("aurora", "runaway", 123_900)
        );
    }

    #[test]
    fn key_differs_per_song() {
        assert_ne!(key_for("a", "b", 0), key_for("a", "c", 0));
    }

    #[test]
    fn empty_cache_has_no_rows() {
        let dir =
            std::env::temp_dir().join(format!("noxglow-lyrics-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let db = dir.join("cache.db");
        init(&db).expect("schema");
        let connection = rusqlite::Connection::open(&db).expect("db");
        let rows: i64 = connection
            .query_row("SELECT COUNT(*) FROM lyrics_cache", [], |row| row.get(0))
            .expect("count");
        assert_eq!(rows, 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn corrupt_payload_is_ignored() {
        let payload = "{not json";
        let parsed = serde_json::from_str::<Lyrics>(payload);
        assert!(parsed.is_err());
    }
}
