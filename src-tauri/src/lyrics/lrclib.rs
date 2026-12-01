use crate::contract::{LyricLine, Lyrics, Track};
use crate::lyrics::lrc;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

const BASE: &str = "https://lrclib.net/api";
const SEARCH_LIMIT: usize = 8;
const ATTEMPTS: usize = 3;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(8);
pub const DURATION_TOLERANCE_MS: u64 = 6_000;

pub type ProviderFuture<'a> = Pin<Box<dyn Future<Output = Option<Lyrics>> + Send + 'a>>;

pub trait LyricsProvider: Send + Sync {
    fn name(&self) -> &'static str;
    fn fetch<'a>(&'a self, client: &'a reqwest::Client, track: &'a Track) -> ProviderFuture<'a>;
}

pub struct LrclibProvider;

impl LyricsProvider for LrclibProvider {
    fn name(&self) -> &'static str {
        "lrclib"
    }

    fn fetch<'a>(&'a self, client: &'a reqwest::Client, track: &'a Track) -> ProviderFuture<'a> {
        Box::pin(async move { fetch(client, track).await })
    }
}

pub fn provider() -> Box<dyn LyricsProvider> {
    Box::new(LrclibProvider)
}

#[derive(Debug, Clone, Deserialize)]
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

async fn get_json<T: DeserializeOwned>(
    client: &reqwest::Client,
    path: &str,
    params: &[(&str, String)],
) -> Option<T> {
    for attempt in 0..ATTEMPTS {
        if attempt > 0 {
            let backoff = 300 * 3u64.pow(attempt as u32 - 1);
            tokio::time::sleep(Duration::from_millis(backoff)).await;
        }
        let sent = client
            .get(format!("{BASE}{path}"))
            .query(params)
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await;
        match sent {
            Ok(response) if response.status().is_success() => {
                if let Ok(value) = response.json::<T>().await {
                    return Some(value);
                }
            }
            Ok(response) if response.status().is_server_error() => {
                tracing::debug!(status = %response.status(), "lrclib server error");
            }
            Ok(response) => {
                tracing::debug!(status = %response.status(), "lrclib refused the request");
                return None;
            }
            Err(error) => {
                tracing::debug!(%error, "lrclib request failed");
            }
        }
    }
    None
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
    if let Some(record) = get_json::<Record>(client, "/get", &exact).await {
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
        if let Some(lyrics) = get_json::<Record>(client, "/get", &loose)
            .await
            .and_then(convert)
        {
            return Some(lyrics);
        }
    }
    search_one(client, &artist, &title, track.duration_ms).await
}

fn with_duration(params: &mut Vec<(&'static str, String)>, duration_seconds: u64) {
    if (1..=3600).contains(&duration_seconds) {
        params.push(("duration", duration_seconds.to_string()));
    }
}

pub async fn search(client: &reqwest::Client, query: &str) -> Vec<Lyrics> {
    let Some(records) = get_json::<Vec<Record>>(client, "/search", &[("q", query.into())]).await
    else {
        return Vec::new();
    };
    records
        .into_iter()
        .filter_map(convert)
        .take(SEARCH_LIMIT)
        .collect()
}

pub fn duration_close(wanted_ms: u64, found_ms: u64, tolerance_ms: u64) -> bool {
    wanted_ms == 0 || found_ms == 0 || wanted_ms.abs_diff(found_ms) <= tolerance_ms
}

fn pick(records: Vec<Record>, title: &str, artist: &str, duration_ms: u64) -> Option<Lyrics> {
    let doubtful: Vec<Record> = records
        .into_iter()
        .filter(|record| crate::lyrics::providers::same_song(title, &record.track_name))
        .collect();
    let mut records: Vec<Record> = doubtful
        .iter()
        .filter(|record| {
            duration_close(
                duration_ms,
                (record.duration * 1000.0) as u64,
                DURATION_TOLERANCE_MS,
            )
        })
        .cloned()
        .collect();
    let has_close = !records.is_empty();
    if !has_close {
        records = doubtful
            .into_iter()
            .filter(|record| record.synced_lyrics.is_some())
            .collect();
    }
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
    let mut picked = records.into_iter().find_map(convert);
    if let Some(lyrics) = picked.as_mut() {
        if !has_close {
            lyrics.timing_doubtful = Some(true);
        }
    }
    picked
}

async fn search_one(
    client: &reqwest::Client,
    artist: &str,
    title: &str,
    duration_ms: u64,
) -> Option<Lyrics> {
    let records = get_json::<Vec<Record>>(
        client,
        "/search",
        &[
            ("track_name", title.to_string()),
            ("artist_name", artist.to_string()),
        ],
    )
    .await?;
    pick(records, title, artist, duration_ms)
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
        .map(|line| LyricLine {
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
        timing_doubtful: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(name: &str, artist: &str, seconds: f64, synced: bool) -> Record {
        Record {
            track_name: name.into(),
            artist_name: artist.into(),
            synced_lyrics: synced.then(|| "[00:01.00] one\n[00:02.00] two".into()),
            plain_lyrics: Some("plain".into()),
            duration: seconds,
            instrumental: false,
        }
    }

    #[test]
    fn duration_within_tolerance_is_accepted() {
        assert!(duration_close(193_000, 196_500, DURATION_TOLERANCE_MS));
    }

    #[test]
    fn duration_outside_tolerance_is_rejected() {
        assert!(!duration_close(193_000, 210_000, DURATION_TOLERANCE_MS));
    }

    #[test]
    fn unknown_duration_accepts_anything() {
        assert!(duration_close(0, 210_000, DURATION_TOLERANCE_MS));
    }

    #[test]
    fn synced_from_the_right_artist_wins() {
        let records = vec![
            record("Runaway", "Cover Band", 193.0, false),
            record("Runaway", "Aurora", 194.0, true),
        ];
        let picked = pick(records, "Runaway", "Aurora", 193_000).expect("lyrics");
        assert!(picked.synced);
        assert_eq!(picked.source, "lrclib:Aurora");
    }

    #[test]
    fn far_away_duration_is_marked_doubtful() {
        let records = vec![record("Runaway", "Aurora", 400.0, true)];
        let picked = pick(records, "Runaway", "Aurora", 193_000).expect("doubtful lyrics");
        assert_eq!(picked.timing_doubtful, Some(true));
    }

    #[test]
    fn close_duration_is_not_doubtful() {
        let records = vec![record("Runaway", "Aurora", 194.0, true)];
        let picked = pick(records, "Runaway", "Aurora", 193_000).expect("lyrics");
        assert_eq!(picked.timing_doubtful, None);
    }

    #[test]
    fn instrumental_entries_are_skipped() {
        let mut instrumental = record("Runaway", "Aurora", 193.0, true);
        instrumental.instrumental = true;
        assert!(pick(vec![instrumental], "Runaway", "Aurora", 193_000).is_none());
    }

    #[test]
    fn plain_lyrics_are_the_fallback() {
        let records = vec![record("Nada", "Sertab", 200.0, false)];
        let picked = pick(records, "Nada", "Sertab", 200_000).expect("plain lyrics");
        assert!(!picked.synced);
        assert_eq!(picked.lines.len(), 1);
    }

    #[test]
    fn empty_results_return_nothing() {
        assert!(pick(Vec::new(), "Runaway", "Aurora", 0).is_none());
    }
}
