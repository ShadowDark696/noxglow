use crate::contract::{LyricLine, LyricWord, Lyrics, Track};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

const BASES: [&str; 2] = [
    "https://liquify-lyrics.crestmeet.workers.dev",
    "https://shadowdark696.github.io/liquify-lyrics",
];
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
        source: "liquify".into(),
    })
}

pub async fn fetch(client: &reqwest::Client, track: &Track) -> Option<Lyrics> {
    let key = lookup_key(&track.artist, &track.title);
    let shard = shard_of(&key);
    for base in BASES {
        let Ok(response) = client.get(format!("{base}/v2/s/{shard}.json")).send().await else {
            continue;
        };
        if !response.status().is_success() {
            continue;
        }
        let Ok(mut entries) = response.json::<HashMap<String, serde_json::Value>>().await else {
            continue;
        };
        let item = entries
            .remove(&key)
            .and_then(|value| serde_json::from_value::<Item>(value).ok());
        return item.and_then(convert);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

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
