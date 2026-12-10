use crate::contract::Lyrics;
use crate::error::Result;
use crate::state::{now_ms, AppState};
use std::path::Path;

const JUNK_LINES: [&str; 5] = [
    "contributors",
    "translations",
    "tracklist",
    "lyrics",
    "traducciones",
];

fn title_from_key(key: &str) -> String {
    key.split('|').nth(2).unwrap_or_default().to_string()
}

fn looks_like_page_header(line: &str, title: &str) -> bool {
    let lower = line.trim().to_ascii_lowercase();
    let words = lower.split_whitespace().count();
    if lower.is_empty() || words > 6 {
        return false;
    }
    if JUNK_LINES.iter().any(|word| lower == *word) {
        return true;
    }
    if lower.contains("contributors") || lower.contains("read more") {
        return true;
    }
    let titled = format!("{title} lyrics").trim().to_lowercase();
    !title.is_empty() && lower == titled
}

fn is_genius_junk(key: &str, payload: &str) -> bool {
    let Ok(lyrics) = serde_json::from_str::<Lyrics>(payload) else {
        return false;
    };
    if !lyrics.source.to_ascii_lowercase().starts_with("genius") {
        return false;
    }
    let title = title_from_key(key);
    lyrics
        .lines
        .iter()
        .take(3)
        .any(|line| looks_like_page_header(&line.text, &title))
}

pub(crate) fn purge_genius_junk(connection: &rusqlite::Connection) -> Result<usize> {
    let mut statement = connection.prepare("SELECT key, payload FROM lyrics_cache")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut keys = Vec::new();
    for row in rows {
        let (key, payload) = row?;
        if is_genius_junk(&key, &payload) {
            keys.push(key);
        }
    }
    drop(statement);
    for key in &keys {
        connection.execute("DELETE FROM lyrics_cache WHERE key = ?1", [key])?;
    }
    Ok(keys.len())
}

pub fn init(db_path: &Path) -> Result<()> {
    let connection = rusqlite::Connection::open(db_path)?;
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS lyrics_cache (
            key TEXT PRIMARY KEY,
            payload TEXT NOT NULL,
            fetched_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS lyrics_offsets (
            track_key TEXT PRIMARY KEY,
            offset_ms INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS lyrics_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );",
    )?;
    let done: Option<String> = connection
        .query_row(
            "SELECT value FROM lyrics_meta WHERE key = 'genius_purge_v1'",
            [],
            |row| row.get(0),
        )
        .ok();
    if done.is_none() {
        let removed = purge_genius_junk(&connection)?;
        connection.execute(
            "INSERT OR REPLACE INTO lyrics_meta (key, value) VALUES ('genius_purge_v1', ?1)",
            [removed.to_string()],
        )?;
    }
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

pub const OFFSET_LIMIT_MS: i64 = 30_000;

pub fn clamp_offset(ms: i64) -> i64 {
    ms.clamp(-OFFSET_LIMIT_MS, OFFSET_LIMIT_MS)
}

pub fn get_offset(state: &AppState, track_key: &str) -> i64 {
    let Ok(connection) = state.db() else {
        return 0;
    };
    let Ok(mut statement) =
        connection.prepare("SELECT offset_ms FROM lyrics_offsets WHERE track_key = ?1")
    else {
        return 0;
    };
    let offset: i64 = statement
        .query_row([track_key], |row| row.get(0))
        .unwrap_or(0);
    clamp_offset(offset)
}

pub fn set_offset(state: &AppState, track_key: &str, ms: i64) -> Result<()> {
    let connection = state.db()?;
    let clamped = clamp_offset(ms);
    if clamped == 0 {
        connection.execute(
            "DELETE FROM lyrics_offsets WHERE track_key = ?1",
            [track_key],
        )?;
        return Ok(());
    }
    connection.execute(
        "INSERT INTO lyrics_offsets (track_key, offset_ms) VALUES (?1, ?2)
         ON CONFLICT(track_key) DO UPDATE SET offset_ms = excluded.offset_ms",
        rusqlite::params![track_key, clamped],
    )?;
    Ok(())
}

pub fn apply_offset(lyrics: &mut Lyrics, offset_ms: i64) {
    let shift = |value: u64| {
        let shifted = value as i64 + offset_ms;
        if shifted < 0 {
            0
        } else {
            shifted as u64
        }
    };
    for line in &mut lyrics.lines {
        line.start_ms = shift(line.start_ms);
        line.end_ms = shift(line.end_ms);
        if let Some(words) = line.words.as_mut() {
            for word in words {
                word.start_ms = shift(word.start_ms);
                word.end_ms = shift(word.end_ms);
            }
        }
    }
}

pub fn file_stamp(state: &AppState, track_key: &str) -> Option<i64> {
    let connection = state.db().ok()?;
    let value: String = connection
        .query_row(
            "SELECT value FROM lyrics_meta WHERE key = ?1",
            [format!("file:{track_key}")],
            |row| row.get(0),
        )
        .ok()?;
    value.parse().ok()
}

pub fn set_file_stamp(state: &AppState, track_key: &str, stamp: i64) -> Result<()> {
    let connection = state.db()?;
    connection.execute(
        "INSERT OR REPLACE INTO lyrics_meta (key, value) VALUES (?1, ?2)",
        rusqlite::params![format!("file:{track_key}"), stamp.to_string()],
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

    fn payload(source: &str, lines: &[&str]) -> String {
        let lyrics = Lyrics {
            synced: false,
            lines: lines
                .iter()
                .map(|text| crate::contract::LyricLine {
                    start_ms: 0,
                    end_ms: 0,
                    text: (*text).to_string(),
                    words: None,
                    agent: None,
                    background: None,
                })
                .collect(),
            source: source.into(),
            timing_doubtful: None,
        };
        serde_json::to_string(&lyrics).expect("payload")
    }

    #[test]
    fn genius_page_headers_are_junk() {
        let key = "v8|aurora|holiday|200";
        assert!(is_genius_junk(
            key,
            &payload(
                "genius:Aurora",
                &["44 Contributors", "Translations", "Holiday Lyrics"]
            )
        ));
        assert!(is_genius_junk(
            key,
            &payload("genius:Aurora", &["Holiday Lyrics", "First real line"])
        ));
        assert!(is_genius_junk(
            key,
            &payload("genius:Aurora", &["Translations"])
        ));
    }

    #[test]
    fn real_genius_lyrics_survive_the_purge() {
        let key = "v8|aurora|holiday|200";
        assert!(!is_genius_junk(
            key,
            &payload(
                "genius:Aurora",
                &["I wrote these lyrics in a notebook", "Second line"]
            )
        ));
        assert!(!is_genius_junk(
            key,
            &payload("genius:Aurora", &["Holiday", "I remember when"])
        ));
    }

    #[test]
    fn other_providers_are_never_purged() {
        let key = "v8|aurora|holiday|200";
        assert!(!is_genius_junk(
            key,
            &payload("lrclib:Aurora", &["44 Contributors", "Translations"])
        ));
    }

    #[test]
    fn a_purge_removes_only_the_junk_rows() {
        let dir =
            std::env::temp_dir().join(format!("noxglow-purge-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let db = dir.join("cache.db");
        let connection = rusqlite::Connection::open(&db).expect("db");
        connection
            .execute_batch("CREATE TABLE lyrics_cache (key TEXT PRIMARY KEY, payload TEXT NOT NULL, fetched_at INTEGER NOT NULL);")
            .expect("schema");
        let junk = payload("genius:Aurora", &["44 Contributors", "Holiday Lyrics"]);
        let good = payload("genius:Aurora", &["Holiday", "I remember when"]);
        connection
            .execute(
                "INSERT INTO lyrics_cache (key, payload, fetched_at) VALUES (?1, ?2, 0)",
                rusqlite::params!["v8|aurora|holiday|200", junk],
            )
            .expect("junk row");
        connection
            .execute(
                "INSERT INTO lyrics_cache (key, payload, fetched_at) VALUES (?1, ?2, 0)",
                rusqlite::params!["v8|aurora|runaway|300", good],
            )
            .expect("good row");
        let removed = purge_genius_junk(&connection).expect("purge");
        assert_eq!(removed, 1);
        let left: i64 = connection
            .query_row("SELECT COUNT(*) FROM lyrics_cache", [], |row| row.get(0))
            .expect("count");
        assert_eq!(left, 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn corrupt_payload_is_ignored() {
        let payload = "{not json";
        let parsed = serde_json::from_str::<Lyrics>(payload);
        assert!(parsed.is_err());
    }
}
