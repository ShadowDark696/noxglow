use crate::contract::{LyricLine, LyricWord, Lyrics, Track};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

pub const BASE: &str = "https://glowverse.crestmeet.workers.dev";
const ARTIST_CUTS: [&str; 9] = [",", "&", ";", "/", " feat", " ft.", " ft ", " x ", " with "];
const TITLE_CUTS: [&str; 3] = ["(", "[", " - "];

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    l: Vec<Line>,
}

#[derive(Deserialize)]
struct Line {
    s: u64,
    e: u64,
    w: Vec<(String, u64, u64)>,
    #[serde(default)]
    b: Option<Vec<(String, u64, u64)>>,
}

fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|letter| match letter {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'ē' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'ī' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'ū' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            'ý' | 'ÿ' => 'y',
            other => other,
        })
        .filter(|letter| letter.is_alphanumeric())
        .collect()
}

fn cut(text: &str, marks: &[&str]) -> String {
    let lowered = text.to_lowercase();
    let end = marks
        .iter()
        .filter_map(|mark| lowered.find(mark).filter(|index| *index > 0))
        .min();
    match end {
        Some(index) => lowered[..index].to_string(),
        None => lowered,
    }
}

pub fn lookup_key(artist: &str, title: &str) -> String {
    let clean = fold(&cut(title, &TITLE_CUTS));
    let title = if clean.is_empty() { fold(title) } else { clean };
    format!("{}|{}", fold(&cut(artist, &ARTIST_CUTS)), title)
}

pub fn shard_of(key: &str) -> String {
    hex::encode(Sha256::digest(key.as_bytes()))[..3].to_string()
}

fn words(rows: Vec<(String, u64, u64)>) -> Vec<LyricWord> {
    rows.into_iter()
        .map(|(text, start_ms, end_ms)| LyricWord {
            start_ms,
            end_ms: end_ms.max(start_ms + 1),
            text,
            syllables: None,
        })
        .collect()
}

fn convert(item: Item) -> Option<Lyrics> {
    let lines: Vec<LyricLine> = item
        .l
        .into_iter()
        .map(|line| {
            let text = line
                .w
                .iter()
                .map(|row| row.0.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            LyricLine {
                start_ms: line.s,
                end_ms: line.e,
                text,
                words: Some(words(line.w)),
                agent: None,
                background: line.b.map(words).filter(|value| !value.is_empty()),
            }
        })
        .collect();
    (!lines.is_empty()).then(|| Lyrics {
        synced: true,
        lines,
        source: "glowverse".into(),
        timing_doubtful: None,
    })
}

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let key = lookup_key(&track.artist, &track.title);
    let shard = shard_of(&key);
    let response = client
        .get(format!("{BASE}/v2/s/{shard}.json"))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let mut entries = response
        .json::<HashMap<String, serde_json::Value>>()
        .await
        .ok()?;
    entries
        .remove(&key)
        .and_then(|value| serde_json::from_value::<Item>(value).ok())
        .and_then(convert)
}

fn timed(words: &[LyricWord]) -> Vec<(String, u64, u64)> {
    words
        .iter()
        .filter(|word| !word.text.trim().is_empty())
        .map(|word| {
            (
                word.text.trim().to_string(),
                word.start_ms,
                word.end_ms.max(word.start_ms),
            )
        })
        .collect()
}

pub fn submission(track: &Track, lyrics: &Lyrics) -> Option<serde_json::Value> {
    if !lyrics.synced {
        return None;
    }
    let lines: Vec<serde_json::Value> = lyrics
        .lines
        .iter()
        .filter(|line| !line.text.trim().is_empty())
        .map(|line| {
            let mut words = line.words.as_deref().map(timed).unwrap_or_default();
            if words.is_empty() {
                words.push((
                    line.text.trim().to_string(),
                    line.start_ms,
                    line.end_ms.max(line.start_ms),
                ));
            }
            let mut entry = serde_json::json!({
                "s": line.start_ms,
                "e": line.end_ms.max(line.start_ms),
                "w": words,
            });
            if let Some(background) = line
                .background
                .as_deref()
                .map(timed)
                .filter(|rows| !rows.is_empty())
            {
                entry["b"] = serde_json::json!(background);
            }
            entry
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(serde_json::json!({
        "key": lookup_key(&track.artist, &track.title),
        "artist": track.artist,
        "title": track.title,
        "durationMs": track.duration_ms,
        "lines": lines,
    }))
}

pub async fn share(
    client: &reqwest::Client,
    track: &Track,
    lyrics: &Lyrics,
) -> crate::error::Result<u64> {
    let body = submission(track, lyrics).ok_or_else(|| {
        crate::error::AppError::InvalidInput("these lyrics have no timing to share".into())
    })?;
    let response = client
        .post(format!("{BASE}/submit"))
        .json(&body)
        .send()
        .await?;
    let status = response.status();
    let reply: serde_json::Value = response.json().await.unwrap_or_default();
    if !status.is_success() {
        let reason = reply["error"].as_str().unwrap_or("rejected").to_string();
        return Err(crate::error::AppError::InvalidInput(reason));
    }
    Ok(reply["id"].as_u64().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submission_needs_timing_and_fills_missing_words() {
        let track = Track {
            id: "t".into(),
            source: crate::contract::SourceId::Local,
            title: "Espresso".into(),
            artist: "Sabrina Carpenter".into(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 175_000,
            explicit: false,
        };
        let line = LyricLine {
            start_ms: 1000,
            end_ms: 2500,
            text: "now he's thinking".into(),
            words: None,
            agent: None,
            background: None,
        };
        let mut lyrics = Lyrics {
            synced: false,
            lines: vec![line],
            source: "lrclib".into(),
            timing_doubtful: None,
        };
        assert!(submission(&track, &lyrics).is_none());
        lyrics.synced = true;
        let body = submission(&track, &lyrics).expect("body");
        assert_eq!(body["key"], "sabrinacarpenter|espresso");
        assert_eq!(body["lines"][0]["w"][0][0], "now he's thinking");
        assert_eq!(body["lines"][0]["w"][0][1], 1000);
    }

    #[test]
    fn keys_match_the_python_side() {
        let cases = [
            (
                "Camila Cabello, Young Thug",
                "Havana (feat. Young Thug)",
                "camilacabello|havana",
                "a3b",
            ),
            (
                "Sabrina Carpenter",
                "Espresso",
                "sabrinacarpenter|espresso",
                "6ed",
            ),
            (
                "Bad Bunny",
                "Tití Me Preguntó",
                "badbunny|titimepregunto",
                "c4b",
            ),
            ("IU", "좋은 날", "iu|좋은날", "f25"),
            (
                "Lil Nas X",
                "Old Town Road - Remix",
                "lilnasx|oldtownroad",
                "841",
            ),
        ];
        for (artist, title, key, shard) in cases {
            assert_eq!(lookup_key(artist, title), key);
            assert_eq!(shard_of(key), shard);
        }
    }
}
