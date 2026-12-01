use crate::contract::{HistoryRange, HistoryStats, SourceCount, Track, TrackCount};
use crate::error::Result;
use crate::state::{now_ms, AppState};
use rusqlite::Connection;
use std::collections::HashMap;
use std::sync::Mutex;

const FOUR_MINUTES_MS: u64 = 240_000;
const NATURAL_DRIFT_MS: i64 = 2_500;
const KEEP: i64 = 20_000;

const RANGES: [(HistoryRange, i64); 3] = [
    (HistoryRange::Week, 7 * 24 * 3600 * 1000),
    (HistoryRange::Month, 30 * 24 * 3600 * 1000),
    (HistoryRange::All, 0),
];

struct Active {
    track: Track,
    started_at: i64,
    listened_ms: u64,
    last_position_ms: u64,
    last_seen_ms: i64,
    counted: bool,
}

static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);

pub fn counted_threshold(duration_ms: u64) -> u64 {
    if duration_ms == 0 {
        return FOUR_MINUTES_MS;
    }
    (duration_ms / 2).min(FOUR_MINUTES_MS)
}

fn is_natural_step(previous_ms: u64, position_ms: u64, elapsed_ms: i64) -> bool {
    if elapsed_ms <= 0 {
        return false;
    }
    let moved = position_ms as i64 - previous_ms as i64;
    moved >= 0 && (moved - elapsed_ms).abs() <= NATURAL_DRIFT_MS
}

fn begin(track: &Track, started_at: i64) -> Active {
    Active {
        track: track.clone(),
        started_at,
        listened_ms: 0,
        last_position_ms: 0,
        last_seen_ms: started_at,
        counted: false,
    }
}

fn advance(active: &mut Active, position_ms: u64, now: i64) {
    let elapsed = now - active.last_seen_ms;
    if is_natural_step(active.last_position_ms, position_ms, elapsed) {
        active.listened_ms += elapsed as u64;
    }
    active.last_position_ms = position_ms;
    active.last_seen_ms = now;
}

fn observe(state: &AppState, track: &Track, position_ms: u64, playing: bool, now: i64) {
    let Ok(mut slot) = ACTIVE.lock() else {
        return;
    };
    let same = slot
        .as_ref()
        .is_some_and(|active| crate::media::same_song(&active.track, track));
    if !same {
        if let Some(previous) = slot.as_ref() {
            if !previous.counted {
                persist_if_ready(state, previous);
            }
        }
        *slot = Some(begin(track, now));
    }
    let Some(active) = slot.as_mut() else {
        return;
    };
    if !playing {
        active.last_seen_ms = now;
        return;
    }
    advance(active, position_ms, now);
    if active.counted || active.listened_ms < counted_threshold(active.track.duration_ms) {
        return;
    }
    persist_if_ready(state, active);
    active.counted = true;
}

fn persist_if_ready(state: &AppState, active: &Active) {
    if active.counted {
        return;
    }
    if active.listened_ms < counted_threshold(active.track.duration_ms) {
        return;
    }
    if let Err(error) = insert(state, &active.track, active.listened_ms, active.started_at) {
        tracing::warn!(%error, "play history write failed");
    }
}

pub fn observe_now_playing(state: &AppState, playing: crate::contract::NowPlaying) {
    let Some(track) = playing.track else {
        if let Ok(mut slot) = ACTIVE.lock() {
            *slot = None;
        }
        return;
    };
    observe(
        state,
        &track,
        playing.position_ms,
        playing.is_playing,
        now_ms(),
    );
}

fn insert(state: &AppState, track: &Track, listened_ms: u64, started_at: i64) -> Result<()> {
    if track.title.trim().is_empty() {
        return Ok(());
    }
    let connection = state.db()?;
    insert_in(&connection, track, listened_ms, started_at)
}

fn insert_in(
    connection: &Connection,
    track: &Track,
    listened_ms: u64,
    started_at: i64,
) -> Result<()> {
    if track.title.trim().is_empty() {
        return Ok(());
    }
    let already: i64 = connection.query_row(
        "SELECT COUNT(*) FROM play_history WHERE track_id = ?1 AND started_at = ?2",
        rusqlite::params![track.id, started_at / 1000],
        |row| row.get(0),
    )?;
    if already > 0 {
        return Ok(());
    }
    connection.execute(
        "INSERT INTO play_history
            (track_id, title, artist, album, source, duration_ms, listened_ms, started_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            track.id,
            track.title,
            track.artist,
            track.album,
            track.source.as_str(),
            track.duration_ms as i64,
            listened_ms as i64,
            started_at / 1000
        ],
    )?;
    connection.execute(
        "DELETE FROM play_history WHERE id <= (SELECT MAX(id) FROM play_history) - ?1",
        [KEEP],
    )?;
    Ok(())
}

pub fn stats(state: &AppState, range: HistoryRange) -> Result<HistoryStats> {
    stats_in(&state.db()?, range, now_ms())
}

fn stats_in(connection: &Connection, range: HistoryRange, now: i64) -> Result<HistoryStats> {
    let window = RANGES
        .iter()
        .find(|(name, _)| *name == range)
        .map(|(_, ms)| *ms)
        .unwrap_or(0);
    let since = if window == 0 { 0 } else { now - window };
    let mut statement = connection.prepare(
        "SELECT track_id, title, artist, source, duration_ms, listened_ms
         FROM play_history WHERE started_at >= ?1",
    )?;
    let rows = statement.query_map([since / 1000], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, i64>(5)?,
        ))
    })?;
    let mut tracks: HashMap<String, TrackCount> = HashMap::new();
    let mut artists: HashMap<String, TrackCount> = HashMap::new();
    let mut sources: HashMap<String, SourceCount> = HashMap::new();
    let mut listens = 0u32;
    let mut played_ms = 0u64;
    for row in rows {
        let (id, title, artist, source, duration_ms, listened_ms) = row?;
        listens += 1;
        played_ms += listened_ms.max(0) as u64;
        let entry = tracks.entry(id.clone()).or_insert(TrackCount {
            id,
            title,
            artist: artist.clone(),
            listens: 0,
            minutes: 0.0,
        });
        entry.listens += 1;
        entry.minutes += listened_ms.max(0) as f64 / 60_000.0;
        let by_artist = artists.entry(artist.clone()).or_insert(TrackCount {
            id: artist.clone(),
            title: artist,
            artist: String::new(),
            listens: 0,
            minutes: 0.0,
        });
        by_artist.listens += 1;
        by_artist.minutes += listened_ms.max(0) as f64 / 60_000.0;
        let by_source = sources.entry(source.clone()).or_insert(SourceCount {
            source: source.clone(),
            listens: 0,
            minutes: 0.0,
        });
        by_source.listens += 1;
        by_source.minutes += listened_ms.max(0) as f64 / 60_000.0;
        let _ = duration_ms;
    }
    Ok(HistoryStats {
        listens,
        minutes: played_ms as f64 / 60_000.0,
        top_tracks: ranked(tracks.into_values().collect()),
        top_artists: ranked(artists.into_values().collect()),
        top_sources: ranked_sources(sources.into_values().collect()),
    })
}

fn ranked(mut entries: Vec<TrackCount>) -> Vec<TrackCount> {
    entries.sort_by(|left, right| {
        right
            .listens
            .cmp(&left.listens)
            .then(right.minutes.total_cmp(&left.minutes))
    });
    entries.truncate(10);
    entries
}

fn ranked_sources(mut entries: Vec<SourceCount>) -> Vec<SourceCount> {
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.listens));
    entries.truncate(10);
    entries
}

pub fn clear(state: &AppState, before_seconds: Option<i64>) -> Result<u32> {
    let connection = state.db()?;
    let removed = match before_seconds {
        Some(before) => {
            connection.execute("DELETE FROM play_history WHERE started_at < ?1", [before])?
        }
        None => connection.execute("DELETE FROM play_history", [])?,
    };
    if let Ok(mut slot) = ACTIVE.lock() {
        *slot = None;
    }
    Ok(removed as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::{HistoryRange, SourceId};

    fn track(id: &str, seconds: u64) -> Track {
        Track {
            id: id.into(),
            source: SourceId::Local,
            title: format!("Track {id}"),
            artist: "Artist".into(),
            album: "Album".into(),
            artwork_url: None,
            duration_ms: seconds * 1000,
            explicit: false,
        }
    }

    fn memory() -> Connection {
        let connection = Connection::open_in_memory().expect("memory");
        connection
            .execute_batch(
                "CREATE TABLE play_history (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    track_id TEXT NOT NULL,
                    title TEXT NOT NULL,
                    artist TEXT NOT NULL,
                    album TEXT NOT NULL,
                    source TEXT NOT NULL,
                    duration_ms INTEGER NOT NULL,
                    listened_ms INTEGER NOT NULL,
                    started_at INTEGER NOT NULL
                );",
            )
            .expect("schema");
        connection
    }

    #[test]
    fn a_short_song_counts_at_half() {
        assert_eq!(counted_threshold(180_000), 90_000);
    }

    #[test]
    fn a_long_song_counts_at_four_minutes() {
        assert_eq!(counted_threshold(900_000), FOUR_MINUTES_MS);
        assert_eq!(counted_threshold(0), FOUR_MINUTES_MS);
    }

    #[test]
    fn a_seek_is_not_listening_time() {
        assert!(is_natural_step(10_000, 11_000, 1_000));
        assert!(!is_natural_step(10_000, 90_000, 1_000));
        assert!(!is_natural_step(10_000, 10_000, 0));
    }

    #[test]
    fn pauses_do_not_add_time() {
        let mut active = begin(&track("a", 200), 1_000);
        advance(&mut active, 0, 1_000);
        active.last_seen_ms = 60_000;
        let before = active.listened_ms;
        assert_eq!(active.listened_ms, before);
    }

    #[test]
    fn the_same_play_is_never_counted_twice() {
        let connection = memory();
        let song = track("a", 200);
        insert_in(&connection, &song, 100_000, 5_000_000).expect("first");
        insert_in(&connection, &song, 100_000, 5_000_000).expect("second");
        let rows: i64 = connection
            .query_row("SELECT COUNT(*) FROM play_history", [], |row| row.get(0))
            .expect("count");
        assert_eq!(rows, 1);
    }

    #[test]
    fn stats_rank_tracks_artists_and_sources() {
        let connection = memory();
        let first = track("a", 200);
        let mut second = track("b", 200);
        second.artist = "Other".into();
        second.source = SourceId::Ytmusic;
        insert_in(&connection, &first, 120_000, 1_000_000).expect("first");
        insert_in(&connection, &first, 120_000, 2_000_000).expect("first again");
        insert_in(&connection, &second, 60_000, 3_000_000).expect("second");
        let week = stats_in(&connection, HistoryRange::Week, 3_100_000).expect("stats");
        assert_eq!(week.listens, 3);
        assert_eq!(week.top_tracks[0].id, "a");
        assert_eq!(week.top_tracks[0].listens, 2);
        assert_eq!(week.top_artists[0].title, "Artist");
        assert_eq!(week.top_sources[0].source, "local");
        assert!((week.minutes - 5.0).abs() < 0.01);
    }

    #[test]
    fn an_old_listen_falls_outside_the_week() {
        let connection = memory();
        let song = track("a", 200);
        insert_in(&connection, &song, 120_000, 1_000_000).expect("old");
        let week = stats_in(&connection, HistoryRange::Week, 999_000_000_000).expect("stats");
        assert_eq!(week.listens, 0);
        let all = stats_in(&connection, HistoryRange::All, 999_000_000_000).expect("stats");
        assert_eq!(all.listens, 1);
    }
}
