pub mod genius;
pub mod kugou;
pub mod kuwo;
pub mod netease;
pub mod qq;
pub mod spicy;

use crate::contract::{LyricLine, Lyrics, Track};
use crate::state::AppState;

pub async fn fetch(state: &AppState, track: &Track) -> Option<Lyrics> {
    let client = &state.http;
    let mut best: Option<Lyrics> = None;
    let mut candidates = Vec::new();
    candidates.push(spicy::fetch(client, track).await);
    candidates.push(crate::lyrics::lrclib::fetch(client, track).await);
    candidates.push(netease::fetch(client, track).await);
    candidates.push(kugou::fetch(client, track).await);
    candidates.push(qq::fetch(client, track).await);
    candidates.push(kuwo::fetch(client, track).await);
    candidates.push(genius::fetch(client, track).await);
    if let Some(value) = candidates.iter().flatten().find(|value| value.synced) {
        return Some(value.clone());
    }
    for candidate in candidates.into_iter().flatten() {
        if candidate.synced {
            return Some(candidate);
        }
        if best.is_none() && !candidate.lines.is_empty() {
            best = Some(candidate);
        }
    }
    best
}

pub fn from_lrc(text: &str, source: &str) -> Option<Lyrics> {
    let mut lyrics = crate::lyrics::lrc::parse(text);
    if lyrics.lines.is_empty() {
        return None;
    }
    lyrics.source = source.to_string();
    Some(lyrics)
}

pub fn from_plain(text: &str, source: &str) -> Option<Lyrics> {
    let lines: Vec<LyricLine> = text
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| LyricLine {
            start_ms: 0,
            end_ms: 0,
            text: line.to_string(),
            words: None,
            agent: None,
        })
        .collect();
    if lines.is_empty() {
        return None;
    }
    Some(Lyrics {
        synced: false,
        lines,
        source: source.to_string(),
    })
}

pub fn query(track: &Track) -> String {
    format!("{} {}", track.title.trim(), track.artist.trim())
        .trim()
        .to_string()
}

pub fn seconds(track: &Track) -> u64 {
    track.duration_ms / 1000
}
