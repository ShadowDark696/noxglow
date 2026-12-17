use crate::contract::{Album, AlbumKind, Artist, SearchResult, SourceId, Track};
use crate::error::Result;
use serde_json::{json, Value};
use std::collections::HashSet;

const SEARCH_URL: &str = "https://music.youtube.com/youtubei/v1/search";
const BROWSE_URL: &str = "https://music.youtube.com/youtubei/v1/browse";
const NEXT_URL: &str = "https://music.youtube.com/youtubei/v1/next";
const SONG_FILTER: &str = "EgWKAQIIAWoKEAkQBRAKEAMQBA%3D%3D";
const ARTIST_FILTER: &str = "EgWKAQIgAWoKEAkQBRAKEAMQBA%3D%3D";
const ALBUM_FILTER: &str = "EgWKAQIYAWoKEAkQBRAKEAMQBA%3D%3D";

pub async fn search(client: &reqwest::Client, query: &str) -> Result<SearchResult> {
    let (songs, artists, albums) = tokio::join!(
        request(client, query, SONG_FILTER),
        request(client, query, ARTIST_FILTER),
        request(client, query, ALBUM_FILTER)
    );
    let mut candidates = Vec::new();
    collect_tracks(&songs?, &mut candidates);
    let mut seen = HashSet::new();
    let tracks: Vec<Track> = candidates
        .into_iter()
        .filter(|track| seen.insert(track.id.clone()))
        .take(25)
        .collect();
    let mut rows = Vec::new();
    if let Ok(payload) = &artists {
        collect_rows(payload, &mut rows);
    }
    let mut artist_seen = HashSet::new();
    let artists: Vec<Artist> = rows
        .iter()
        .filter_map(|item| read_artist(item))
        .filter(|artist| artist_seen.insert(artist.id.clone()))
        .take(12)
        .collect();
    let mut rows = Vec::new();
    if let Ok(payload) = &albums {
        collect_rows(payload, &mut rows);
    }
    let mut album_seen = HashSet::new();
    let albums: Vec<Album> = rows
        .iter()
        .filter_map(|item| read_album(item))
        .filter(|album| album_seen.insert(album.id.clone()))
        .take(12)
        .collect();
    Ok(SearchResult {
        top: tracks,
        artists,
        albums,
    })
}

async fn request(client: &reqwest::Client, query: &str, params: &str) -> Result<Value> {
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
        "params": params
    });
    let payload = client
        .post(SEARCH_URL)
        .header("Origin", "https://music.youtube.com")
        .header("Referer", "https://music.youtube.com/")
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(payload)
}

fn collect_rows<'a>(value: &'a Value, out: &mut Vec<&'a Value>) {
    match value {
        Value::Object(map) => {
            if let Some(item) = map.get("musicResponsiveListItemRenderer") {
                out.push(item);
                return;
            }
            for child in map.values() {
                collect_rows(child, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_rows(item, out);
            }
        }
        _ => {}
    }
}

fn thumbnail(item: &Value, size: u32) -> String {
    item.pointer("/thumbnail/musicThumbnailRenderer/thumbnail/thumbnails")
        .and_then(Value::as_array)
        .and_then(|list| list.last())
        .and_then(|thumbnail| thumbnail.get("url"))
        .and_then(Value::as_str)
        .map(|url| match url.split_once("=w") {
            Some((base, _)) => format!("{base}=w{size}-h{size}"),
            None => url.to_string(),
        })
        .unwrap_or_default()
}

fn find_text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    match value {
        Value::Object(map) => map
            .get(key)
            .and_then(Value::as_str)
            .or_else(|| map.values().find_map(|child| find_text(child, key))),
        Value::Array(items) => items.iter().find_map(|child| find_text(child, key)),
        _ => None,
    }
}

fn read_artist(item: &Value) -> Option<Artist> {
    let browse = item
        .pointer("/navigationEndpoint/browseEndpoint/browseId")
        .and_then(Value::as_str)?;
    if !browse.starts_with("UC") {
        return None;
    }
    Some(Artist {
        id: format!("ytmusic:{browse}"),
        name: column_text(item, 0)?,
        image_url: thumbnail(item, 400),
    })
}

fn read_album(item: &Value) -> Option<Album> {
    let list = find_text(item, "playlistId").filter(|id| id.starts_with("OLAK"))?;
    let line = column_text(item, 1).unwrap_or_default();
    let parts: Vec<&str> = line.split(" \u{2022} ").map(str::trim).collect();
    let kind = match parts.first().copied() {
        Some("Single") => AlbumKind::Single,
        Some("EP") => AlbumKind::Ep,
        _ => AlbumKind::Album,
    };
    Some(Album {
        id: format!("ytmusic:{list}"),
        title: column_text(item, 0)?,
        year: parts.last().and_then(|year| year.parse().ok()),
        kind,
        artwork_url: thumbnail(item, 544),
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

pub async fn radio(client: &reqwest::Client, video_id: &str) -> Result<Vec<Track>> {
    let body = json!({
        "context": {
            "client": {
                "clientName": "WEB_REMIX",
                "clientVersion": "1.20240101.01.00",
                "hl": "en",
                "gl": "US"
            }
        },
        "videoId": video_id,
        "playlistId": format!("RDAMVM{video_id}"),
        "isAudioOnly": true
    });
    let payload: Value = client
        .post(NEXT_URL)
        .header("Origin", "https://music.youtube.com")
        .header("Referer", "https://music.youtube.com/")
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(radio_tracks(&payload, video_id))
}

fn radio_tracks(payload: &Value, video_id: &str) -> Vec<Track> {
    let mut rows = Vec::new();
    collect_panel(payload, &mut rows);
    let mut seen = HashSet::from([format!("ytmusic:{video_id}")]);
    rows.into_iter()
        .filter_map(read_panel_item)
        .filter(|track| seen.insert(track.id.clone()))
        .collect()
}

fn collect_panel<'a>(value: &'a Value, out: &mut Vec<&'a Value>) {
    match value {
        Value::Object(map) => {
            if let Some(item) = map.get("playlistPanelVideoRenderer") {
                out.push(item);
                return;
            }
            for child in map.values() {
                collect_panel(child, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_panel(item, out);
            }
        }
        _ => {}
    }
}

fn read_panel_item(item: &Value) -> Option<Track> {
    let video_id = item.get("videoId")?.as_str()?;
    let title = item.get("title").and_then(text_of)?;
    let byline = item
        .get("longBylineText")
        .and_then(text_of)
        .unwrap_or_default();
    let mut parts = byline.split(" \u{2022} ").map(str::trim);
    let artist = parts.next().unwrap_or_default().to_string();
    let album = parts.next().unwrap_or_default().to_string();
    let duration_ms = item
        .get("lengthText")
        .and_then(text_of)
        .and_then(|value| parse_duration(&value))
        .unwrap_or(0);
    let artwork_url = item
        .pointer("/thumbnail/thumbnails")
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
        artist,
        album,
        artwork_url,
        duration_ms,
        explicit: false,
    })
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn durations_parse_from_columns() {
        assert_eq!(parse_duration("3:07"), Some(187_000));
        assert_eq!(parse_duration("1:02:03"), Some(3_723_000));
        assert_eq!(parse_duration("no"), None);
    }

    #[test]
    fn thumbnails_are_resized_to_the_requested_square() {
        let item = json!({"thumbnail": {"musicThumbnailRenderer": {"thumbnail": {"thumbnails": [
            {"url": "https://img.test/a=w60-h60"},
            {"url": "https://img.test/a=w544-h544"}
        ]}}}});
        assert_eq!(thumbnail(&item, 400), "https://img.test/a=w400-h400");
    }

    #[test]
    fn a_track_needs_a_short_video_id_and_a_title() {
        let good: serde_json::Map<String, Value> = serde_json::from_value(json!({
            "videoId": "dQw4w9WgXcQ",
            "title": {"runs": [{"text": "Never "}, {"text": "Gonna"}]},
            "longBylineText": {"runs": [{"text": "Rick Astley"}]},
            "lengthText": {"simpleText": "3:33"}
        }))
        .expect("json");
        let track = read_track(&good).expect("track");
        assert_eq!(track.id, "ytmusic:dQw4w9WgXcQ");
        assert_eq!(track.title, "Never Gonna");
        assert_eq!(track.artist, "Rick Astley");
        assert_eq!(track.duration_ms, 213_000);

        let too_long: serde_json::Map<String, Value> = serde_json::from_value(json!({
            "videoId": "aaaaaaaaaaaaaaaaaaaaaaaa",
            "title": "x"
        }))
        .expect("json");
        assert!(read_track(&too_long).is_none());

        let untitled: serde_json::Map<String, Value> = serde_json::from_value(json!({
            "videoId": "abc",
            "title": "   "
        }))
        .expect("json");
        assert!(read_track(&untitled).is_none());
    }

    #[test]
    fn the_radio_skips_the_playing_song_and_splits_the_byline() {
        let payload = json!({
            "contents": [
                { "playlistPanelVideoRenderer": {
                    "videoId": "Rgrt_8mXrK8",
                    "title": { "runs": [{ "text": "Get Lucky" }] },
                    "longBylineText": { "runs": [{ "text": "Daft Punk \u{2022} Random Access Memories \u{2022} 2013" }] }
                } },
                { "playlistPanelVideoRenderer": {
                    "videoId": "qPRNIHxLhmc",
                    "title": { "runs": [{ "text": "I Feel It Coming" }] },
                    "longBylineText": { "runs": [{ "text": "The Weeknd \u{2022} Starboy \u{2022} 2016" }] },
                    "lengthText": { "runs": [{ "text": "4:30" }] }
                } }
            ]
        });
        let tracks = radio_tracks(&payload, "Rgrt_8mXrK8");
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].id, "ytmusic:qPRNIHxLhmc");
        assert_eq!(tracks[0].artist, "The Weeknd");
        assert_eq!(tracks[0].album, "Starboy");
        assert_eq!(tracks[0].duration_ms, 270_000);
    }

    #[test]
    fn playlist_rows_skip_the_song_badge_and_the_duration() {
        let item = json!({
            "playlistItemData": {"videoId": "abc123"},
            "flexColumns": [
                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Song"}]}}},
                {"musicResponsiveListItemFlexColumnRenderer": {"text": {"runs": [{"text": "Artist \u{2022} Album \u{2022} 3:07"}]}}}
            ]
        });
        let track = read_list_item(&item).expect("track");
        assert_eq!(track.title, "Song");
        assert_eq!(track.artist, "Artist");
        assert_eq!(track.album, "Album");
        assert_eq!(track.duration_ms, 187_000);
    }
}
