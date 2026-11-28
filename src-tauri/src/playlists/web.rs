use crate::contract::{Playlist, SourceId, Track};
use crate::error::{AppError, Result};
use crate::state::AppState;
use serde::Deserialize;
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::oneshot;

const WAIT: Duration = Duration::from_secs(60);

static WAITER: Mutex<Option<oneshot::Sender<String>>> = Mutex::new(None);

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reply {
    #[serde(default)]
    lists: Vec<WebList>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebList {
    id: String,
    title: String,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    artwork_url: Option<String>,
    #[serde(default)]
    tracks: Vec<WebTrack>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebTrack {
    video_id: String,
    title: String,
    #[serde(default)]
    artist: String,
    #[serde(default)]
    album: String,
    #[serde(default)]
    artwork_url: Option<String>,
    #[serde(default)]
    duration_ms: u64,
}

pub fn receive(text: &str) {
    if let Some(sender) = WAITER.lock().ok().and_then(|mut slot| slot.take()) {
        let _ = sender.send(text.to_string());
    }
}

pub async fn sync(state: &AppState) -> Result<Vec<Playlist>> {
    if !crate::media::browser_bridge::is_connected() {
        return Err(AppError::Message("browser extension not connected".into()));
    }
    let (sender, receiver) = oneshot::channel();
    if let Ok(mut slot) = WAITER.lock() {
        *slot = Some(sender);
    }
    crate::media::browser_bridge::send_action(state, "web-playlists", serde_json::json!({}))?;
    let text = tokio::time::timeout(WAIT, receiver)
        .await
        .map_err(|_| AppError::Message("the browser took too long to answer".into()))?
        .map_err(|_| AppError::Message("the browser did not answer".into()))?;
    let reply: Reply = serde_json::from_str(&text)?;
    if let Some(error) = reply.error {
        return Err(AppError::Message(error));
    }
    let mut saved = crate::playlists::list(state)?;
    for list in reply.lists {
        saved = crate::playlists::save(state, &playlist(list))?;
    }
    Ok(saved)
}

fn source_of(value: Option<&str>) -> SourceId {
    match value {
        Some("soundcloud") => SourceId::Soundcloud,
        _ => SourceId::Ytmusic,
    }
}

fn playlist(list: WebList) -> Playlist {
    let source = source_of(list.source.as_deref());
    let tracks: Vec<Track> = list
        .tracks
        .into_iter()
        .map(|track| Track {
            id: format!("{}:{}", source.as_str(), track.video_id),
            source,
            title: track.title,
            artist: track.artist,
            album: track.album,
            artwork_url: track.artwork_url,
            duration_ms: track.duration_ms,
            explicit: false,
        })
        .collect();
    Playlist {
        id: format!("web:{}:{}", source.as_str(), list.id),
        name: list.title,
        cover_url: list
            .artwork_url
            .or_else(|| tracks.first().and_then(|track| track.artwork_url.clone())),
        tracks,
        read_only: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_a_web_list() {
        let reply: Reply = serde_json::from_str(
            r#"{"type":"web-playlists","lists":[{"id":"PL1","title":"Mix","tracks":[{"videoId":"abc","title":"Song","artist":"Band","durationMs":1000}]}]}"#,
        )
        .unwrap();
        let mapped = playlist(reply.lists.into_iter().next().unwrap());
        assert_eq!(mapped.id, "web:ytmusic:PL1");
        assert_eq!(mapped.tracks[0].id, "ytmusic:abc");
        assert_eq!(mapped.tracks[0].duration_ms, 1000);
        assert!(mapped.read_only);
    }

    #[test]
    fn maps_a_soundcloud_list() {
        let reply: Reply = serde_json::from_str(
            r#"{"type":"web-playlists","lists":[{"id":"dj/sets/night","title":"Night","source":"soundcloud","tracks":[{"videoId":"dj/night-track","title":"Track"}]}]}"#,
        )
        .unwrap();
        let mapped = playlist(reply.lists.into_iter().next().unwrap());
        assert_eq!(mapped.id, "web:soundcloud:dj/sets/night");
        assert_eq!(mapped.tracks[0].id, "soundcloud:dj/night-track");
        assert_eq!(mapped.tracks[0].source, SourceId::Soundcloud);
    }

    #[test]
    fn a_list_without_tracks_is_kept() {
        let reply: Reply =
            serde_json::from_str(r#"{"lists":[{"id":"PL2","title":"Empty"}]}"#).unwrap();
        let mapped = playlist(reply.lists.into_iter().next().unwrap());
        assert!(mapped.tracks.is_empty());
        assert_eq!(mapped.id, "web:ytmusic:PL2");
    }
}
