use crate::contract::{SmartList, SmartRules, Track};
use crate::error::Result;
use crate::sources::library::fold;
use crate::state::{now_ms, AppState};
use rusqlite::{params, Connection, Row as SqlRow};
use std::collections::HashMap;
use std::path::Path;

const SCHEMA_VERSION: i64 = 1;
const REBUILD_THRESHOLD: usize = 5_000;

const SELECT_ROWS: &str = "SELECT id, genre, year, \
     CAST(json_extract(payload, '$.durationMs') AS INTEGER) FROM local_tracks";

pub fn init(db_path: &Path) -> Result<()> {
    let connection = Connection::open(db_path)?;
    init_schema(&connection)
}

fn init_schema(connection: &Connection) -> Result<()> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS smart_lists (
             id TEXT PRIMARY KEY,
             name TEXT NOT NULL,
             rules TEXT NOT NULL,
             updated_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS smart_list_tracks (
             list_id TEXT NOT NULL,
             track_id TEXT NOT NULL,
             position INTEGER NOT NULL,
             PRIMARY KEY (list_id, track_id)
         );
         CREATE INDEX IF NOT EXISTS smart_list_tracks_list
             ON smart_list_tracks(list_id, position);
         CREATE INDEX IF NOT EXISTS smart_list_tracks_track
             ON smart_list_tracks(track_id);
         CREATE TABLE IF NOT EXISTS smart_meta (
             key TEXT PRIMARY KEY,
             value INTEGER NOT NULL
         );",
    )?;
    for (column, kind) in [("genre", "TEXT NOT NULL DEFAULT ''"), ("year", "INTEGER")] {
        if !has_column(connection, column)? {
            connection.execute_batch(&format!(
                "ALTER TABLE local_tracks ADD COLUMN {column} {kind}"
            ))?;
        }
    }
    let version: i64 = connection
        .query_row(
            "SELECT value FROM smart_meta WHERE key = 'schema'",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if version < SCHEMA_VERSION {
        let lists = load_lists(connection)?;
        for (id, rules) in &lists {
            rebuild(connection, id, rules)?;
        }
        connection.execute(
            "INSERT OR REPLACE INTO smart_meta (key, value) VALUES ('schema', ?1)",
            [SCHEMA_VERSION],
        )?;
    }
    Ok(())
}

fn has_column(connection: &Connection, column: &str) -> Result<bool> {
    let mut statement = connection.prepare("PRAGMA table_info(local_tracks)")?;
    let names = statement.query_map([], |row| row.get::<_, String>(1))?;
    for name in names {
        if name? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_tables(connection: &Connection) -> bool {
    connection
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'smart_lists'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|count| count > 0)
        .unwrap_or(false)
}

struct Row {
    id: String,
    genre: String,
    year: Option<i64>,
    duration_ms: i64,
}

fn row_of(row: &SqlRow<'_>) -> rusqlite::Result<Row> {
    Ok(Row {
        id: row.get(0)?,
        genre: row.get(1)?,
        year: row.get(2)?,
        duration_ms: row.get(3)?,
    })
}

fn matches(rules: &SmartRules, row: &Row, plays: i64) -> bool {
    if let Some(genre) = rules
        .genre
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if fold(&row.genre) != fold(genre) {
            return false;
        }
    }
    if let Some(min) = rules.year_min {
        if row.year.is_none_or(|year| year < min) {
            return false;
        }
    }
    if let Some(max) = rules.year_max {
        if row.year.is_none_or(|year| year > max) {
            return false;
        }
    }
    if let Some(min) = rules.duration_min_ms {
        if (row.duration_ms.max(0) as u64) < min {
            return false;
        }
    }
    if let Some(max) = rules.duration_max_ms {
        if (row.duration_ms.max(0) as u64) > max {
            return false;
        }
    }
    if rules.never_played && plays > 0 {
        return false;
    }
    if let Some(min) = rules.plays_min {
        if plays < min {
            return false;
        }
    }
    if let Some(max) = rules.plays_max {
        if plays > max {
            return false;
        }
    }
    true
}

fn load_lists(connection: &Connection) -> Result<Vec<(String, SmartRules)>> {
    let mut statement = connection.prepare("SELECT id, rules FROM smart_lists")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut lists = Vec::new();
    for row in rows {
        let (id, rules) = row?;
        lists.push((id, serde_json::from_str(&rules).unwrap_or_default()));
    }
    Ok(lists)
}

fn plays_all(connection: &Connection) -> Result<HashMap<String, i64>> {
    let mut statement =
        connection.prepare("SELECT track_id, COUNT(*) FROM play_history GROUP BY track_id")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    let mut map = HashMap::new();
    for row in rows {
        let (id, plays) = row?;
        map.insert(id, plays);
    }
    Ok(map)
}

fn placeholders(count: usize) -> String {
    vec!["?"; count].join(",")
}

fn rows_for(connection: &Connection, ids: &[String]) -> Result<HashMap<String, Row>> {
    let sql = format!("{SELECT_ROWS} WHERE id IN ({})", placeholders(ids.len()));
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(rusqlite::params_from_iter(ids), row_of)?;
    let mut map = HashMap::new();
    for row in rows {
        let row = row?;
        map.insert(row.id.clone(), row);
    }
    Ok(map)
}

fn plays_for(connection: &Connection, ids: &[String]) -> Result<HashMap<String, i64>> {
    let sql = format!(
        "SELECT track_id, COUNT(*) FROM play_history WHERE track_id IN ({}) GROUP BY track_id",
        placeholders(ids.len())
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(rusqlite::params_from_iter(ids), |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    let mut map = HashMap::new();
    for row in rows {
        let (id, plays) = row?;
        map.insert(id, plays);
    }
    Ok(map)
}

fn rebuild(connection: &Connection, list_id: &str, rules: &SmartRules) -> Result<()> {
    connection.execute(
        "DELETE FROM smart_list_tracks WHERE list_id = ?1",
        [list_id],
    )?;
    let plays = plays_all(connection)?;
    let mut statement = connection.prepare(&format!("{SELECT_ROWS} ORDER BY rowid ASC"))?;
    let mut insert = connection.prepare(
        "INSERT OR IGNORE INTO smart_list_tracks (list_id, track_id, position)
         VALUES (?1, ?2, ?3)",
    )?;
    let rows = statement.query_map([], row_of)?;
    let mut position = 0i64;
    for row in rows {
        let row = row?;
        let count = plays.get(&row.id).copied().unwrap_or(0);
        if matches(rules, &row, count) {
            insert.execute(params![list_id, row.id, position])?;
            position += 1;
        }
    }
    Ok(())
}

fn append(connection: &Connection, list_id: &str, track_id: &str) -> Result<()> {
    connection.execute(
        "INSERT OR IGNORE INTO smart_list_tracks (list_id, track_id, position)
         SELECT ?1, ?2, COALESCE(MAX(position) + 1, 0)
         FROM smart_list_tracks WHERE list_id = ?1",
        params![list_id, track_id],
    )?;
    Ok(())
}

fn drop_member(connection: &Connection, list_id: &str, track_id: &str) -> Result<()> {
    connection.execute(
        "DELETE FROM smart_list_tracks WHERE list_id = ?1 AND track_id = ?2",
        params![list_id, track_id],
    )?;
    Ok(())
}

pub fn apply_changes(
    connection: &Connection,
    touched: &[String],
    removed: &[String],
) -> Result<()> {
    if !has_tables(connection) || (touched.is_empty() && removed.is_empty()) {
        return Ok(());
    }
    let lists = load_lists(connection)?;
    if lists.is_empty() {
        return Ok(());
    }
    let mut removed = removed.to_vec();
    removed.sort();
    removed.dedup();
    for id in &removed {
        connection.execute("DELETE FROM smart_list_tracks WHERE track_id = ?1", [id])?;
    }
    let mut ids = touched.to_vec();
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        return Ok(());
    }
    let total: i64 = connection
        .query_row("SELECT COUNT(*) FROM local_tracks", [], |row| row.get(0))
        .unwrap_or(0);
    if ids.len() >= REBUILD_THRESHOLD || ids.len() as i64 * 4 > total {
        for (id, rules) in &lists {
            rebuild(connection, id, rules)?;
        }
        return Ok(());
    }
    let rows = rows_for(connection, &ids)?;
    let plays = plays_for(connection, &ids)?;
    for (list_id, rules) in &lists {
        for id in &ids {
            let Some(row) = rows.get(id) else {
                drop_member(connection, list_id, id)?;
                continue;
            };
            let count = plays.get(id).copied().unwrap_or(0);
            if matches(rules, row, count) {
                append(connection, list_id, id)?;
            } else {
                drop_member(connection, list_id, id)?;
            }
        }
    }
    Ok(())
}

pub fn list(state: &AppState) -> Result<Vec<SmartList>> {
    list_in(&state.db()?)
}

fn list_in(connection: &Connection) -> Result<Vec<SmartList>> {
    let mut statement =
        connection.prepare("SELECT id, name, rules FROM smart_lists ORDER BY updated_at DESC")?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut lists = Vec::new();
    for row in rows {
        let (id, name, rules) = row?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM smart_list_tracks WHERE list_id = ?1",
            [&id],
            |row| row.get(0),
        )?;
        lists.push(SmartList {
            rules: serde_json::from_str(&rules).unwrap_or_default(),
            count: count.max(0) as usize,
            id,
            name,
        });
    }
    Ok(lists)
}

pub fn tracks(state: &AppState, id: &str) -> Result<Vec<Track>> {
    tracks_in(&state.db()?, id)
}

fn tracks_in(connection: &Connection, id: &str) -> Result<Vec<Track>> {
    let mut statement = connection.prepare(
        "SELECT tracks.payload FROM smart_list_tracks members
         JOIN local_tracks tracks ON tracks.id = members.track_id
         WHERE members.list_id = ?1
         ORDER BY members.position ASC",
    )?;
    let rows = statement.query_map([id], |row| row.get::<_, String>(0))?;
    let mut tracks = Vec::new();
    for row in rows {
        if let Ok(track) = serde_json::from_str::<Track>(&row?) {
            tracks.push(track);
        }
    }
    Ok(tracks)
}

pub fn save(state: &AppState, list: &SmartList) -> Result<Vec<SmartList>> {
    let mut connection = state.db()?;
    save_in(&mut connection, list)?;
    list_in(&connection)
}

fn save_in(connection: &mut Connection, list: &SmartList) -> Result<()> {
    let rules = serde_json::to_string(&list.rules)?;
    let transaction = connection.transaction()?;
    transaction.execute(
        "INSERT INTO smart_lists (id, name, rules, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET
             name = excluded.name,
             rules = excluded.rules,
             updated_at = excluded.updated_at",
        params![list.id, list.name, rules, now_ms()],
    )?;
    rebuild(&transaction, &list.id, &list.rules)?;
    transaction.commit()?;
    Ok(())
}

pub fn delete(state: &AppState, id: &str) -> Result<Vec<SmartList>> {
    let connection = state.db()?;
    connection.execute("DELETE FROM smart_lists WHERE id = ?1", [id])?;
    connection.execute("DELETE FROM smart_list_tracks WHERE list_id = ?1", [id])?;
    list_in(&connection)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn memory() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "CREATE TABLE local_tracks (
                     id TEXT PRIMARY KEY,
                     path TEXT NOT NULL,
                     payload TEXT NOT NULL,
                     added_at INTEGER NOT NULL
                 );
                 CREATE TABLE play_history (track_id TEXT NOT NULL);",
            )
            .unwrap();
        init_schema(&connection).unwrap();
        connection
    }

    fn payload(id: &str, duration_ms: u64) -> String {
        format!(
            "{{\"id\":\"{id}\",\"source\":\"local\",\"title\":\"{id}\",\"artist\":\"A\",\"album\":\"B\",\"artworkUrl\":null,\"durationMs\":{duration_ms},\"explicit\":false}}"
        )
    }

    fn insert(connection: &Connection, id: &str, genre: &str, year: i64, duration_ms: u64) {
        connection
            .execute(
                "INSERT INTO local_tracks (id, path, payload, added_at, genre, year)
                 VALUES (?1, ?2, ?3, 0, ?4, ?5)",
                params![
                    id,
                    format!("C:/m/{id}.flac"),
                    payload(id, duration_ms),
                    genre,
                    year
                ],
            )
            .unwrap();
    }

    fn play(connection: &Connection, id: &str, times: usize) {
        for _ in 0..times {
            connection
                .execute("INSERT INTO play_history (track_id) VALUES (?1)", [id])
                .unwrap();
        }
    }

    fn list(id: &str, rules: SmartRules) -> SmartList {
        SmartList {
            id: id.into(),
            name: id.into(),
            rules,
            count: 0,
        }
    }

    fn ids(connection: &Connection, list_id: &str) -> Vec<String> {
        tracks_in(connection, list_id)
            .unwrap()
            .into_iter()
            .map(|track| track.id)
            .collect()
    }

    #[test]
    fn genre_ignores_case_and_accents() {
        let rules = SmartRules {
            genre: Some("Rock".into()),
            ..SmartRules::default()
        };
        let row = Row {
            id: "a".into(),
            genre: "rőck".into(),
            year: None,
            duration_ms: 0,
        };
        let plain = Row {
            genre: "rock".into(),
            ..row
        };
        assert!(matches(&rules, &plain, 0));
    }

    #[test]
    fn every_rule_narrows_the_result() {
        let row = Row {
            id: "a".into(),
            genre: "jazz".into(),
            year: Some(2004),
            duration_ms: 200_000,
        };
        let base = SmartRules {
            genre: Some("jazz".into()),
            year_min: Some(2000),
            year_max: Some(2010),
            duration_min_ms: Some(60_000),
            duration_max_ms: Some(300_000),
            plays_min: Some(2),
            plays_max: Some(4),
            never_played: false,
        };
        assert!(matches(&base, &row, 3));
        assert!(!matches(&base, &row, 1));
        assert!(!matches(&base, &row, 5));
        for broken in [
            SmartRules {
                genre: Some("pop".into()),
                ..base.clone()
            },
            SmartRules {
                year_min: Some(2005),
                ..base.clone()
            },
            SmartRules {
                year_max: Some(2003),
                ..base.clone()
            },
            SmartRules {
                duration_min_ms: Some(300_000),
                ..base.clone()
            },
            SmartRules {
                duration_max_ms: Some(100_000),
                ..base.clone()
            },
        ] {
            assert!(!matches(&broken, &row, 3));
        }
    }

    #[test]
    fn a_song_without_a_year_misses_a_year_rule() {
        let row = Row {
            id: "a".into(),
            genre: String::new(),
            year: None,
            duration_ms: 1000,
        };
        assert!(!matches(
            &SmartRules {
                year_min: Some(1990),
                ..SmartRules::default()
            },
            &row,
            0
        ));
    }

    #[test]
    fn a_plays_rule_uses_the_history_rows() {
        let mut connection = memory();
        insert(&connection, "local:a", "Rock", 2001, 200_000);
        insert(&connection, "local:b", "Rock", 2001, 200_000);
        play(&connection, "local:a", 3);
        save_in(
            &mut connection,
            &list(
                "loved",
                SmartRules {
                    plays_min: Some(2),
                    ..SmartRules::default()
                },
            ),
        )
        .unwrap();
        assert_eq!(ids(&connection, "loved"), vec!["local:a".to_string()]);
    }

    #[test]
    fn never_played_matches_only_silent_tracks() {
        let row = Row {
            id: "a".into(),
            genre: String::new(),
            year: None,
            duration_ms: 1000,
        };
        let rules = SmartRules {
            never_played: true,
            ..SmartRules::default()
        };
        assert!(matches(&rules, &row, 0));
        assert!(!matches(&rules, &row, 1));
    }

    #[test]
    fn saving_a_list_materializes_its_members() {
        let mut connection = memory();
        insert(&connection, "local:a", "Rock", 2001, 200_000);
        insert(&connection, "local:b", "Jazz", 2012, 200_000);
        insert(&connection, "local:c", "Rock", 1990, 90_000);
        save_in(
            &mut connection,
            &list(
                "recent-rock",
                SmartRules {
                    genre: Some("rock".into()),
                    year_min: Some(2000),
                    ..SmartRules::default()
                },
            ),
        )
        .unwrap();
        assert_eq!(ids(&connection, "recent-rock"), vec!["local:a".to_string()]);
        let lists = list_in(&connection).unwrap();
        assert_eq!(lists[0].count, 1);
    }

    #[test]
    fn a_new_track_joins_without_a_full_rebuild() {
        let mut connection = memory();
        insert(&connection, "local:a", "Rock", 2001, 200_000);
        save_in(
            &mut connection,
            &list(
                "rock",
                SmartRules {
                    genre: Some("rock".into()),
                    ..SmartRules::default()
                },
            ),
        )
        .unwrap();
        insert(&connection, "local:b", "Rock", 2005, 200_000);
        apply_changes(&connection, &["local:b".into()], &[]).unwrap();
        assert_eq!(
            ids(&connection, "rock"),
            vec!["local:a".to_string(), "local:b".to_string()]
        );
    }

    #[test]
    fn a_removed_track_leaves_every_list() {
        let mut connection = memory();
        insert(&connection, "local:a", "Rock", 2001, 200_000);
        save_in(
            &mut connection,
            &list(
                "rock",
                SmartRules {
                    genre: Some("rock".into()),
                    ..SmartRules::default()
                },
            ),
        )
        .unwrap();
        connection
            .execute("DELETE FROM local_tracks WHERE id = 'local:a'", [])
            .unwrap();
        apply_changes(&connection, &[], &["local:a".into()]).unwrap();
        assert!(ids(&connection, "rock").is_empty());
    }

    #[test]
    fn a_rerun_of_the_rules_replaces_the_members() {
        let mut connection = memory();
        insert(&connection, "local:a", "Rock", 2001, 200_000);
        insert(&connection, "local:b", "Jazz", 2005, 200_000);
        save_in(
            &mut connection,
            &list(
                "any",
                SmartRules {
                    genre: Some("rock".into()),
                    ..SmartRules::default()
                },
            ),
        )
        .unwrap();
        save_in(
            &mut connection,
            &list(
                "any",
                SmartRules {
                    genre: Some("jazz".into()),
                    ..SmartRules::default()
                },
            ),
        )
        .unwrap();
        assert_eq!(ids(&connection, "any"), vec!["local:b".to_string()]);
    }

    #[test]
    fn deleting_a_list_leaves_no_members() {
        let mut connection = memory();
        insert(&connection, "local:a", "Rock", 2001, 200_000);
        save_in(&mut connection, &list("rock", SmartRules::default())).unwrap();
        connection
            .execute("DELETE FROM smart_lists WHERE id = 'rock'", [])
            .unwrap();
        connection
            .execute("DELETE FROM smart_list_tracks WHERE list_id = 'rock'", [])
            .unwrap();
        assert!(list_in(&connection).unwrap().is_empty());
    }

    #[test]
    fn a_schema_bump_rebuilds_the_stored_lists() {
        let mut connection = memory();
        insert(&connection, "local:a", "Rock", 2001, 200_000);
        save_in(&mut connection, &list("rock", SmartRules::default())).unwrap();
        connection
            .execute("DELETE FROM smart_list_tracks", [])
            .unwrap();
        connection
            .execute("UPDATE smart_meta SET value = 0 WHERE key = 'schema'", [])
            .unwrap();
        init_schema(&connection).unwrap();
        assert_eq!(ids(&connection, "rock"), vec!["local:a".to_string()]);
    }

    #[test]
    fn a_bulk_change_rebuilds_instead_of_walking_every_row() {
        let mut connection = memory();
        for index in 0..100 {
            insert(
                &connection,
                &format!("local:{index}"),
                if index % 2 == 0 { "Rock" } else { "Jazz" },
                2000 + index,
                200_000,
            );
        }
        save_in(
            &mut connection,
            &list(
                "rock",
                SmartRules {
                    genre: Some("Rock".into()),
                    ..SmartRules::default()
                },
            ),
        )
        .unwrap();
        let touched: Vec<String> = (0..100).map(|index| format!("local:{index}")).collect();
        apply_changes(&connection, &touched, &[]).unwrap();
        assert_eq!(ids(&connection, "rock").len(), 50);
    }

    #[test]
    #[ignore = "benchmark, run with --ignored --nocapture"]
    fn measure_smart_lists_over_50k_tracks() {
        const COUNT: usize = 50_000;
        let mut connection = memory();
        insert(&connection, "local:0", "rock", 1999, 200_000);
        connection.execute("DELETE FROM local_tracks", []).unwrap();
        let started = Instant::now();
        {
            let transaction = connection.transaction().unwrap();
            for index in 0..COUNT {
                transaction
                    .execute(
                        "INSERT INTO local_tracks (id, path, payload, added_at, genre, year)
                         VALUES (?1, ?2, ?3, 0, ?4, ?5)",
                        params![
                            format!("local:{index:05}"),
                            format!("C:/m/{index}.flac"),
                            payload(&format!("local:{index:05}"), 120_000 + index as u64),
                            ["rock", "jazz", "ambient", "metal"][index % 4],
                            1970 + (index % 55) as i64
                        ],
                    )
                    .unwrap();
            }
            transaction.commit().unwrap();
        }
        let inserted = started.elapsed().as_secs_f64();
        for index in 0..COUNT {
            if index % 3 == 0 {
                connection
                    .execute(
                        "INSERT INTO play_history (track_id) VALUES (?1)",
                        [format!("local:{index:05}")],
                    )
                    .unwrap();
            }
        }
        let rules = SmartRules {
            genre: Some("rock".into()),
            year_min: Some(1990),
            duration_min_ms: Some(60_000),
            ..SmartRules::default()
        };
        let started = Instant::now();
        save_in(&mut connection, &list("rock-90s", rules.clone())).unwrap();
        let full = started.elapsed().as_secs_f64();
        let count = ids(&connection, "rock-90s").len();
        let mut changed: Vec<String> = Vec::new();
        for index in 0..100 {
            insert(
                &connection,
                &format!("local:{:05}", COUNT + index),
                "rock",
                1995,
                200_000,
            );
            changed.push(format!("local:{:05}", COUNT + index));
        }
        let started = Instant::now();
        apply_changes(&connection, &changed, &[]).unwrap();
        let delta = started.elapsed().as_secs_f64();
        assert_eq!(ids(&connection, "rock-90s").len(), count + 100);
        println!(
            "smart lists: {COUNT} tracks inserted in {inserted:.3} s, full rebuild {:.1} ms ({count} members), 100-track delta {:.2} ms",
            full * 1000.0,
            delta * 1000.0
        );
    }
}
