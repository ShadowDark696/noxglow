use crate::contract::{HistoryEntry, Track};
use crate::error::Result;
use crate::state::{now_ms, AppState};

const KEEP: i64 = 500;

pub fn record(state: &AppState, track: &Track) -> Result<()> {
    if track.title.trim().is_empty() {
        return Ok(());
    }
    let connection = state.db()?;
    let last: Option<String> = connection
        .query_row(
            "SELECT track_id FROM history ORDER BY id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .ok();
    let key = format!("{}|{}|{}", track.id, track.title, track.artist);
    if last.as_deref() == Some(key.as_str()) {
        return Ok(());
    }
    connection.execute(
        "INSERT INTO history (track_id, payload, played_at) VALUES (?1, ?2, ?3)",
        rusqlite::params![key, serde_json::to_string(track)?, now_ms()],
    )?;
    connection.execute(
        "DELETE FROM history WHERE id <= (SELECT MAX(id) FROM history) - ?1",
        [KEEP],
    )?;
    Ok(())
}

pub fn list(
    state: &AppState,
    limit: u32,
    page: u32,
    filter: Option<&str>,
) -> Result<Vec<HistoryEntry>> {
    let connection = state.db()?;
    let mut statement = connection.prepare(
        "SELECT payload, played_at FROM history
         WHERE (?1 = '' OR payload LIKE '%' || ?1 || '%')
         ORDER BY id DESC LIMIT ?2 OFFSET ?3",
    )?;
    let needle = filter.unwrap_or_default().to_lowercase();
    let rows = statement.query_map(rusqlite::params![needle, limit, page * limit], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    let mut entries = Vec::new();
    for row in rows {
        let (payload, played_at) = row?;
        if let Ok(track) = serde_json::from_str::<Track>(&payload) {
            entries.push(HistoryEntry { track, played_at });
        }
    }
    Ok(entries)
}

pub fn clear(state: &AppState) -> Result<()> {
    state.db()?.execute("DELETE FROM history", [])?;
    Ok(())
}
