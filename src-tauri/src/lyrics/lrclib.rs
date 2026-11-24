use crate::contract::{Lyrics, Track};
use crate::lyrics::lrc;
use serde::Deserialize;

const BASE: &str = "https://lrclib.net/api";
const SEARCH_LIMIT: usize = 8;

#[derive(Debug, Deserialize)]
struct Record {
    #[serde(rename = "trackName")]
    track_name: String,
    #[serde(rename = "artistName")]
    artist_name: String,
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain_lyrics: Option<String>,
    #[serde(default)]
    duration: f64,
    #[serde(default)]
    instrumental: bool,
}

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let duration = track.duration_ms / 1000;
    let mut exact = vec![
        ("artist_name", track.artist.clone()),
        ("track_name", track.title.clone()),
    ];
    if !track.album.is_empty() {
        exact.push(("album_name", track.album.clone()));
    }
    with_duration(&mut exact, duration);
    let response = client
        .get(format!("{BASE}/get"))
        .query(&exact)
        .send()
        .await
        .ok()?;
    if response.status().is_success() {
        let record: Record = response.json().await.ok()?;
        if let Some(lyrics) = convert(record) {
            return Some(lyrics);
        }
    }
    let title = crate::lyrics::providers::clean_title(&track.title);
    let artist = crate::lyrics::providers::main_artist(&track.artist);
    if title != track.title || artist != track.artist {
        let mut loose = vec![
            ("artist_name", artist.clone()),
            ("track_name", title.clone()),
        ];
        with_duration(&mut loose, duration);
        let response = client
            .get(format!("{BASE}/get"))
            .query(&loose)
            .send()
            .await
            .ok()?;
        if response.status().is_success() {
            if let Some(lyrics) = response.json::<Record>().await.ok().and_then(convert) {
                return Some(lyrics);
            }
        }
    }
    search_one(client, &artist, &title, track.duration_ms).await
}

fn with_duration(params: &mut Vec<(&str, String)>, duration_seconds: u64) {
    if (1..=3600).contains(&duration_seconds) {
        params.push(("duration", duration_seconds.to_string()));
    }
}

pub async fn search(client: &reqwest::Client, query: &str) -> Vec<Lyrics> {
    let response = client
        .get(format!("{BASE}/search"))
        .query(&[("q", query)])
        .send()
        .await;
    let Ok(response) = response else {
        return Vec::new();
    };
    let Ok(records) = response.json::<Vec<Record>>().await else {
        return Vec::new();
    };
    records
        .into_iter()
        .filter_map(convert)
        .take(SEARCH_LIMIT)
        .collect()
}

async fn search_one(
    client: &reqwest::Client,
    artist: &str,
    title: &str,
    duration_ms: u64,
) -> Option<Lyrics> {
    let response = client
        .get(format!("{BASE}/search"))
        .query(&[("track_name", title), ("artist_name", artist)])
        .send()
        .await
        .ok()?;
    let mut records: Vec<Record> = response.json().await.ok()?;
    records.retain(|record| {
        let found_ms = (record.duration * 1000.0) as u64;
        crate::lyrics::providers::same_song(title, &record.track_name)
            && (duration_ms == 0 || found_ms == 0 || duration_ms.abs_diff(found_ms) <= 6_000)
    });
    records.sort_by_key(|record| {
        let artist_match = record
            .artist_name
            .to_lowercase()
            .contains(&artist.to_lowercase());
        let gap = if duration_ms == 0 {
            0
        } else {
            ((record.duration * 1000.0) as u64).abs_diff(duration_ms)
        };
        (!artist_match, record.synced_lyrics.is_none(), gap)
    });
    records.into_iter().find_map(convert)
}

fn convert(record: Record) -> Option<Lyrics> {
    if record.instrumental {
        return None;
    }
    if let Some(synced) = record
        .synced_lyrics
        .filter(|value| !value.trim().is_empty())
    {
        let mut lyrics = lrc::parse(&synced);
        if lyrics.synced {
            lyrics.source = format!("lrclib:{}", record.artist_name);
            return Some(lyrics);
        }
    }
    let plain = record
        .plain_lyrics
        .filter(|value| !value.trim().is_empty())?;
    let lines = plain
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| crate::contract::LyricLine {
            start_ms: 0,
            end_ms: 0,
            text: line.trim().to_string(),
            words: None,
            agent: None,
            background: None,
        })
        .collect();
    Some(Lyrics {
        synced: false,
        lines,
        source: format!("lrclib:{}", record.artist_name),
    })
}
