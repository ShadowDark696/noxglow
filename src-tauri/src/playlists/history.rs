use crate::contract::{HistoryEntry, Track};
use crate::error::Result;
use crate::state::{now_ms, AppState};

const KEEP: i64 = 500;

pub fn record(state: &AppState, track: &Track) -> Result<()> {
    record_in(&state.db()?, track)
}

fn record_in(connection: &rusqlite::Connection, track: &Track) -> Result<()> {
    if track.title.trim().is_empty() {
        return Ok(());
    }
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
    list_in(&state.db()?, limit, page, filter)
}

fn list_in(
    connection: &rusqlite::Connection,
    limit: u32,
    page: u32,
    filter: Option<&str>,
) -> Result<Vec<HistoryEntry>> {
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
    clear_in(&state.db()?)
}

fn clear_in(connection: &rusqlite::Connection) -> Result<()> {
    connection.execute("DELETE FROM history", [])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::SourceId;

    fn memory() -> rusqlite::Connection {
        let connection = rusqlite::Connection::open_in_memory().expect("memory");
        connection
            .execute_batch(
                "CREATE TABLE history (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    track_id TEXT NOT NULL,
                    payload TEXT NOT NULL,
                    played_at INTEGER NOT NULL
                );",
            )
            .expect("schema");
        connection
    }

    fn track(id: &str, title: &str, artist: &str) -> Track {
        Track {
            id: id.into(),
            source: SourceId::Ytmusic,
            title: title.into(),
            artist: artist.into(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 1000,
            explicit: false,
        }
    }

    fn titles(entries: &[HistoryEntry]) -> Vec<&str> {
        entries
            .iter()
            .map(|entry| entry.track.title.as_str())
            .collect()
    }

    fn count(connection: &rusqlite::Connection) -> i64 {
        connection
            .query_row("SELECT COUNT(*) FROM history", [], |row| row.get(0))
            .expect("count")
    }

    #[test]
    fn playing_the_same_song_twice_adds_it_once() {
        let connection = memory();
        let song = track("a", "Song", "Band");
        record_in(&connection, &song).expect("first");
        record_in(&connection, &song).expect("second");
        assert_eq!(count(&connection), 1);
    }

    #[test]
    fn coming_back_to_a_song_later_counts_again() {
        let connection = memory();
        record_in(&connection, &track("a", "A", "Band")).expect("a");
        record_in(&connection, &track("b", "B", "Band")).expect("b");
        record_in(&connection, &track("a", "A", "Band")).expect("a again");
        assert_eq!(count(&connection), 3);
    }

    #[test]
    fn the_same_id_with_another_title_is_another_entry() {
        let connection = memory();
        record_in(&connection, &track("a", "First", "Band")).expect("first");
        record_in(&connection, &track("a", "Second", "Band")).expect("second");
        assert_eq!(count(&connection), 2);
    }

    #[test]
    fn tracks_without_a_title_are_not_recorded() {
        let connection = memory();
        record_in(&connection, &track("a", "   ", "Band")).expect("blank");
        record_in(&connection, &track("b", "", "Band")).expect("empty");
        assert_eq!(count(&connection), 0);
    }

    #[test]
    fn the_newest_play_comes_first() {
        let connection = memory();
        record_in(&connection, &track("a", "A", "Band")).expect("a");
        record_in(&connection, &track("b", "B", "Band")).expect("b");
        let listed = list_in(&connection, 10, 0, None).expect("list");
        assert_eq!(titles(&listed), ["B", "A"]);
    }

    #[test]
    fn filtering_ignores_case_and_takes_any_field() {
        let connection = memory();
        record_in(&connection, &track("a", "Rolling", "Adele")).expect("a");
        record_in(&connection, &track("b", "Other", "Someone")).expect("b");
        assert_eq!(
            titles(&list_in(&connection, 10, 0, Some("ADELE")).expect("by artist")),
            ["Rolling"]
        );
        assert_eq!(
            titles(&list_in(&connection, 10, 0, Some("roll")).expect("by title")),
            ["Rolling"]
        );
        assert!(list_in(&connection, 10, 0, Some("zzz"))
            .expect("nothing")
            .is_empty());
    }

    #[test]
    fn an_empty_filter_lists_everything() {
        let connection = memory();
        record_in(&connection, &track("a", "A", "Band")).expect("a");
        record_in(&connection, &track("b", "B", "Band")).expect("b");
        assert_eq!(
            list_in(&connection, 10, 0, Some("")).expect("list").len(),
            2
        );
        assert_eq!(list_in(&connection, 10, 0, None).expect("list").len(), 2);
    }

    #[test]
    fn pages_walk_back_in_time() {
        let connection = memory();
        for index in 0..5 {
            record_in(
                &connection,
                &track(&format!("{index}"), &format!("T{index}"), "Band"),
            )
            .expect("record");
        }
        assert_eq!(
            titles(&list_in(&connection, 2, 0, None).expect("page one")),
            ["T4", "T3"]
        );
        assert_eq!(
            titles(&list_in(&connection, 2, 1, None).expect("page two")),
            ["T2", "T1"]
        );
        assert_eq!(
            titles(&list_in(&connection, 2, 2, None).expect("page three")),
            ["T0"]
        );
    }

    #[test]
    fn a_zero_limit_lists_nothing() {
        let connection = memory();
        record_in(&connection, &track("a", "A", "Band")).expect("a");
        assert!(list_in(&connection, 0, 0, None).expect("list").is_empty());
    }

    #[test]
    fn clearing_empties_the_history() {
        let connection = memory();
        record_in(&connection, &track("a", "A", "Band")).expect("a");
        clear_in(&connection).expect("clear");
        assert_eq!(count(&connection), 0);
        assert!(list_in(&connection, 10, 0, None).expect("list").is_empty());
    }

    #[test]
    fn only_the_last_five_hundred_plays_are_kept() {
        let connection = memory();
        for index in 0..(KEEP + 5) {
            record_in(&connection, &track(&format!("{index}"), "Same", "Band")).expect("record");
        }
        assert_eq!(count(&connection), KEEP);
        let listed = list_in(&connection, 1, 0, None).expect("list");
        assert_eq!(listed[0].track.id, format!("{}", KEEP + 4));
    }

    #[test]
    fn a_payload_that_is_not_a_track_is_skipped() {
        let connection = memory();
        connection
            .execute(
                "INSERT INTO history (track_id, payload, played_at) VALUES ('x', 'not json', 0)",
                [],
            )
            .expect("insert");
        assert!(list_in(&connection, 10, 0, None).expect("list").is_empty());
    }
}
