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
    instrumental: bool,
}

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let duration = track.duration_ms / 1000;
    let response = client
        .get(format!("{BASE}/get"))
        .query(&[
            ("artist_name", track.artist.as_str()),
            ("track_name", track.title.as_str()),
            ("album_name", track.album.as_str()),
            ("duration", &duration.to_string()),
        ])
        .send()
        .await
        .ok()?;
    if response.status().is_success() {
        let record: Record = response.json().await.ok()?;
        if let Some(lyrics) = convert(record) {
            return Some(lyrics);
        }
    }
    search_one(client, &track.artist, &track.title, track.duration_ms).await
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
    let seconds = duration_ms / 1000;
    records.sort_by_key(|record| {
        let text = record.track_name.to_ascii_lowercase();
        let artist_text = record.artist_name.to_ascii_lowercase();
        let title_match = text == title.to_ascii_lowercase();
        let artist_match = artist_text.contains(&artist.to_ascii_lowercase());
        let synced = record.synced_lyrics.is_some();
        (!(title_match && artist_match && synced), !synced, seconds)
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
        })
        .collect();
    Some(Lyrics {
        synced: false,
        lines,
        source: format!("lrclib:{}", record.artist_name),
    })
}
