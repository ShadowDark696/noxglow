use crate::contract::{SearchResult, SourceId, Track};
use crate::error::{AppError, Result};
use serde::Deserialize;
use std::sync::Mutex;

static CLIENT_ID: Mutex<Option<String>> = Mutex::new(None);

#[derive(Debug, Deserialize)]
struct SearchPayload {
    #[serde(default)]
    collection: Vec<Item>,
}

#[derive(Debug, Deserialize)]
struct User {
    #[serde(default)]
    username: String,
}

#[derive(Debug, Deserialize)]
struct Item {
    #[serde(default)]
    id: u64,
    #[serde(default)]
    title: String,
    #[serde(default)]
    duration: u64,
    #[serde(default)]
    permalink_url: String,
    #[serde(default)]
    artwork_url: Option<String>,
    #[serde(default)]
    user: Option<User>,
    #[serde(default)]
    streamable: bool,
}

pub async fn search(client: &reqwest::Client, query: &str) -> Result<SearchResult> {
    let client_id = resolve_client_id(client).await?;
    let response = client
        .get("https://api-v2.soundcloud.com/search/tracks")
        .query(&[("q", query), ("client_id", &client_id), ("limit", "20")])
        .send()
        .await?
        .error_for_status()?;
    let payload: SearchPayload = response.json().await?;
    let tracks = payload
        .collection
        .into_iter()
        .filter(|item| item.streamable)
        .map(|item| Track {
            id: if item.permalink_url.is_empty() {
                format!("soundcloud:{}", item.id)
            } else {
                format!("soundcloud:{}", item.permalink_url)
            },
            source: SourceId::Soundcloud,
            title: item.title,
            artist: item.user.map(|user| user.username).unwrap_or_default(),
            album: String::new(),
            artwork_url: item
                .artwork_url
                .map(|url| url.replace("-large", "-t500x500")),
            duration_ms: item.duration,
            explicit: false,
        })
        .collect();
    Ok(SearchResult {
        top: tracks,
        artists: Vec::new(),
        albums: Vec::new(),
    })
}

async fn resolve_client_id(client: &reqwest::Client) -> Result<String> {
    if let Some(value) = cached_client_id() {
        return Ok(value);
    }
    let html = client
        .get("https://soundcloud.com")
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    let marker = "client_id:\"";
    let start = html
        .find(marker)
        .map(|index| index + marker.len())
        .ok_or_else(|| AppError::Message("soundcloud client id not found".into()))?;
    let rest = &html[start..];
    let end = rest
        .find('"')
        .ok_or_else(|| AppError::Message("soundcloud client id malformed".into()))?;
    let value = rest[..end].to_string();
    if let Ok(mut slot) = CLIENT_ID.lock() {
        *slot = Some(value.clone());
    }
    Ok(value)
}

fn cached_client_id() -> Option<String> {
    CLIENT_ID.lock().ok().and_then(|value| value.clone())
}
