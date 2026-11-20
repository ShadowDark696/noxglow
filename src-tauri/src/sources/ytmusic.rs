use crate::contract::{SearchResult, SourceId, Track};
use crate::error::Result;
use serde_json::{json, Value};
use std::collections::HashSet;

const SEARCH_URL: &str = "https://music.youtube.com/youtubei/v1/search";
const BROWSE_URL: &str = "https://music.youtube.com/youtubei/v1/browse";
const SONG_FILTER: &str = "EgWKAQIIAWoKEAkQBRAKEAMQBA%3D%3D";

pub async fn search(client: &reqwest::Client, query: &str) -> Result<SearchResult> {
    let body = json!({
        "context": {
            "client": {
                "clientName": "WEB_REMIX",
                "clientVersion": "1.20240101.01.00",
                "hl": "en",
                "gl": "US"
            }
        },
        "query": query,
        "params": SONG_FILTER
    });
    let response = client
        .post(SEARCH_URL)
        .header("Origin", "https://music.youtube.com")
        .header("Referer", "https://music.youtube.com/")
        .json(&body)
        .send()
        .await?
        .error_for_status()?;
    let payload: Value = response.json().await?;
    let mut candidates = Vec::new();
    collect_tracks(&payload, &mut candidates);
    let mut seen = HashSet::new();
    let tracks: Vec<Track> = candidates
        .into_iter()
        .filter(|track| seen.insert(track.id.clone()))
        .take(25)
        .collect();
    Ok(SearchResult {
        top: tracks,
        artists: Vec::new(),
        albums: Vec::new(),
    })
}

pub async fn playlist(client: &reqwest::Client, list_id: &str) -> Result<Vec<Track>> {
    let body = json!({
        "context": {
            "client": {
                "clientName": "WEB_REMIX",
                "clientVersion": "1.20240101.01.00",
                "hl": "en",
                "gl": "US"
            }
        },
        "browseId": format!("VL{list_id}")
    });
    let response = client
        .post(BROWSE_URL)
        .header("Origin", "https://music.youtube.com")
        .header("Referer", "https://music.youtube.com/")
        .json(&body)
        .send()
        .await?
        .error_for_status()?;
    let payload: Value = response.json().await?;
    let mut candidates = Vec::new();
    collect_tracks(&payload, &mut candidates);
    let mut seen = HashSet::new();
    Ok(candidates
        .into_iter()
        .filter(|track| seen.insert(track.id.clone()))
        .collect())
}

fn collect_tracks(value: &Value, out: &mut Vec<Track>) {
    match value {
        Value::Object(map) => {
            if let Some(item) = map.get("musicResponsiveListItemRenderer") {
                if let Some(track) = read_list_item(item) {
                    out.push(track);
                }
                return;
            }
            if let Some(track) = read_track(map) {
                out.push(track);
            }
            for child in map.values() {
                collect_tracks(child, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_tracks(item, out);
            }
        }
        _ => {}
    }
}

fn column_text(item: &Value, index: usize) -> Option<String> {
    item.get("flexColumns")?
        .get(index)?
        .pointer("/musicResponsiveListItemFlexColumnRenderer/text")
        .and_then(text_of)
}

fn read_list_item(item: &Value) -> Option<Track> {
    let video_id = item
        .pointer("/playlistItemData/videoId")
        .or_else(|| {
            item.pointer("/overlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint/videoId")
        })?
        .as_str()?;
    let title = column_text(item, 0)?;
    let line = column_text(item, 1).unwrap_or_default();
    let mut parts: Vec<&str> = line.split(" \u{2022} ").map(str::trim).collect();
    if parts
        .first()
        .is_some_and(|first| matches!(*first, "Song" | "Video"))
    {
        parts.remove(0);
    }
    let duration_ms = parts
        .last()
        .and_then(|last| parse_duration(last))
        .unwrap_or(0);
    if duration_ms > 0 {
        parts.pop();
    }
    let artwork_url = item
        .pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(Value::as_array)
        .and_then(|list| list.last())
        .and_then(|thumbnail| thumbnail.get("url"))
        .and_then(Value::as_str)
        .map(|url| match url.split_once("=w") {
            Some((base, _)) => format!("{base}=w544-h544"),
            None => url.to_string(),
        });
    Some(Track {
        id: format!("ytmusic:{video_id}"),
        source: SourceId::Ytmusic,
        title,
        artist: parts
            .first()
            .map(|artist| artist.to_string())
            .unwrap_or_default(),
        album: parts
            .get(1)
            .map(|album| album.to_string())
            .unwrap_or_default(),
        artwork_url,
        duration_ms,
        explicit: false,
    })
}

fn read_track(map: &serde_json::Map<String, Value>) -> Option<Track> {
    let video_id = map.get("videoId")?.as_str()?;
    if video_id.is_empty() || video_id.len() > 20 {
        return None;
    }
    let title = map
        .get("title")
        .and_then(text_of)
        .or_else(|| map.get("headline").and_then(text_of))?;
    if title.trim().is_empty() {
        return None;
    }
    let artist = map
        .get("longBylineText")
        .and_then(text_of)
        .or_else(|| map.get("shortBylineText").and_then(text_of))
        .or_else(|| map.get("subtitle").and_then(text_of))
        .unwrap_or_default();
    let duration_ms = map
        .get("lengthText")
        .and_then(text_of)
        .and_then(|value| parse_duration(&value))
        .unwrap_or(0);
    let artwork_url = map
        .get("thumbnail")
        .and_then(|value| value.get("thumbnails"))
        .and_then(|value| value.as_array())
        .and_then(|list| list.last())
        .and_then(|item| item.get("url"))
        .and_then(|value| value.as_str())
        .map(|value| value.to_string());
    Some(Track {
        id: format!("ytmusic:{video_id}"),
        source: SourceId::Ytmusic,
        title,
        artist,
        album: String::new(),
        artwork_url,
        duration_ms,
        explicit: false,
    })
}

fn text_of(value: &Value) -> Option<String> {
    if let Some(text) = value.as_str() {
        return Some(text.to_string());
    }
    if let Some(text) = value.get("simpleText").and_then(|value| value.as_str()) {
        return Some(text.to_string());
    }
    let runs = value.get("runs")?.as_array()?;
    let joined: String = runs
        .iter()
        .filter_map(|run| run.get("text").and_then(|value| value.as_str()))
        .collect::<Vec<_>>()
        .join("");
    if joined.trim().is_empty() {
        None
    } else {
        Some(joined)
    }
}

fn parse_duration(value: &str) -> Option<u64> {
    let parts: Vec<&str> = value.trim().split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [minutes, seconds] => (
            0u64,
            minutes.parse::<u64>().ok()?,
            seconds.parse::<u64>().ok()?,
        ),
        [hours, minutes, seconds] => (
            hours.parse::<u64>().ok()?,
            minutes.parse::<u64>().ok()?,
            seconds.parse::<u64>().ok()?,
        ),
        _ => return None,
    };
    Some((hours * 3600 + minutes * 60 + seconds) * 1000)
}
