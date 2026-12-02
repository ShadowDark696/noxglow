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
    let mut found = client_id_in(&html);
    if found.is_none() {
        for script in asset_scripts(&html).into_iter().rev().take(8) {
            let Ok(response) = client.get(&script).send().await else {
                continue;
            };
            let Ok(body) = response.text().await else {
                continue;
            };
            found = client_id_in(&body);
            if found.is_some() {
                break;
            }
        }
    }
    let value = found.ok_or_else(|| AppError::Message("soundcloud client id not found".into()))?;
    if let Ok(mut slot) = CLIENT_ID.lock() {
        *slot = Some(value.clone());
    }
    Ok(value)
}

fn client_id_in(text: &str) -> Option<String> {
    ["client_id:\"", "client_id=", "\"client_id\":\""]
        .iter()
        .find_map(|marker| {
            let start = text.find(marker)? + marker.len();
            let value: String = text[start..]
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            (value.len() >= 20).then_some(value)
        })
}

fn asset_scripts(html: &str) -> Vec<String> {
    html.split("src=\"")
        .skip(1)
        .filter_map(|part| part.split('"').next())
        .filter(|url| url.contains("sndcdn.com/assets/") && url.ends_with(".js"))
        .map(str::to_string)
        .collect()
}

fn cached_client_id() -> Option<String> {
    CLIENT_ID.lock().ok().and_then(|value| value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_id_is_read_from_the_page_script() {
        let html = r#"<script>window.__sc={client_id:"a1b2c3d4e5f6g7h8i9j0k1l2"};</script>"#;
        assert_eq!(
            client_id_in(html).as_deref(),
            Some("a1b2c3d4e5f6g7h8i9j0k1l2")
        );
        assert_eq!(client_id_in("client_id=short"), None);
        assert_eq!(client_id_in("nothing here"), None);
    }

    #[test]
    fn only_soundcloud_asset_scripts_are_kept() {
        let html = r#"<script src="https://a-v2.sndcdn.com/assets/50-abc.js"></script>
            <script src="https://a-v2.sndcdn.com/assets/logo.png"></script>
            <script src="https://example.com/other.js"></script>"#;
        assert_eq!(
            asset_scripts(html),
            vec!["https://a-v2.sndcdn.com/assets/50-abc.js".to_string()]
        );
    }
}
