use crate::contract::Track;
use serde::Deserialize;

const SEARCH_URL: &str = "https://itunes.apple.com/search";
const LOOKUP_URL: &str = "https://itunes.apple.com/lookup";
const COUNTRY: &str = "us";

#[derive(Debug, Deserialize)]
struct Response {
    #[serde(default)]
    results: Vec<Item>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    track_name: Option<String>,
    #[serde(default)]
    artist_name: Option<String>,
    #[serde(default)]
    artist_id: Option<u64>,
    #[serde(default)]
    preview_url: Option<String>,
}

pub struct AppleVideo {
    pub url: String,
    pub is_own: bool,
}

fn without_brackets(text: &str) -> String {
    let mut depth = 0usize;
    text.chars()
        .filter(|character| match character {
            '(' | '[' => {
                depth += 1;
                false
            }
            ')' | ']' => {
                depth = depth.saturating_sub(1);
                false
            }
            _ => depth == 0,
        })
        .collect()
}

fn simple(text: &str) -> String {
    without_brackets(text)
        .to_lowercase()
        .chars()
        .map(|character| {
            if character.is_alphanumeric() {
                character
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn lead_artist(artist: &str) -> String {
    let lower = artist.to_lowercase();
    let cut = [",", " & ", " feat.", " ft.", " x ", " with "]
        .iter()
        .filter_map(|separator| lower.find(separator))
        .min()
        .unwrap_or(lower.len());
    simple(&lower[..cut])
}

fn song_parts(track: &Track) -> Vec<(String, String)> {
    let mut parts = Vec::new();
    for separator in [" - ", " \u{2013} ", " \u{2014} "] {
        if let Some((left, right)) = track.title.split_once(separator) {
            parts.push((lead_artist(left), simple(right)));
            break;
        }
    }
    let artist = simple(&track.artist);
    let title = simple(&track.title);
    let song = title
        .strip_prefix(&artist)
        .map(|rest| rest.trim().to_string())
        .filter(|rest| !rest.is_empty())
        .unwrap_or(title);
    parts.push((lead_artist(&track.artist), song));
    parts.retain(|(artist, song)| !artist.is_empty() && !song.is_empty());
    parts.dedup();
    parts
}

fn is_same_song(item_title: &str, wanted: &str) -> bool {
    let candidate = simple(item_title);
    !candidate.is_empty()
        && (candidate == wanted
            || wanted.starts_with(&format!("{candidate} "))
            || candidate.starts_with(&format!("{wanted} ")))
}

fn is_by(item: &Item, artist: &str) -> bool {
    simple(item.artist_name.as_deref().unwrap_or_default()).contains(artist)
}

async fn fetch(client: &reqwest::Client, url: &str, query: &[(&str, &str)]) -> Vec<Item> {
    let Ok(response) = client.get(url).query(query).send().await else {
        return Vec::new();
    };
    response
        .json::<Response>()
        .await
        .map(|body| body.results)
        .unwrap_or_default()
}

fn videos(items: Vec<Item>) -> Vec<Item> {
    items
        .into_iter()
        .filter(|item| item.kind.as_deref() == Some("music-video") && item.preview_url.is_some())
        .collect()
}

async fn search(client: &reqwest::Client, term: &str, entity: &str) -> Vec<Item> {
    fetch(
        client,
        SEARCH_URL,
        &[
            ("term", term),
            ("entity", entity),
            ("limit", "15"),
            ("country", COUNTRY),
        ],
    )
    .await
}

async fn artist_id(client: &reqwest::Client, artist: &str, found: &[Item]) -> Option<String> {
    if let Some(id) = found
        .iter()
        .filter(|item| is_by(item, artist))
        .find_map(|item| item.artist_id)
    {
        return Some(id.to_string());
    }
    search(client, artist, "musicArtist")
        .await
        .iter()
        .filter(|item| simple(item.artist_name.as_deref().unwrap_or_default()) == artist)
        .find_map(|item| item.artist_id)
        .map(|id| id.to_string())
}

fn own_video(items: &[Item], artist: &str, song: &str) -> Option<AppleVideo> {
    let own = items.iter().find(|item| {
        is_by(item, artist) && is_same_song(item.track_name.as_deref().unwrap_or_default(), song)
    })?;
    Some(AppleVideo {
        url: own.preview_url.clone()?,
        is_own: true,
    })
}

fn pick_artist_video(videos: &[Item], wanted: &str) -> Option<String> {
    if videos.is_empty() {
        return None;
    }
    let seed = wanted.chars().fold(0u32, |hash, character| {
        hash.wrapping_mul(31).wrapping_add(character as u32)
    });
    videos[seed as usize % videos.len()].preview_url.clone()
}

pub async fn find(client: &reqwest::Client, track: &Track) -> Option<AppleVideo> {
    for (artist, song) in song_parts(track) {
        let found = videos(search(client, &format!("{song} {artist}"), "musicVideo").await);
        if let Some(own) = own_video(&found, &artist, &song) {
            return Some(own);
        }
        let Some(id) = artist_id(client, &artist, &found).await else {
            continue;
        };
        let catalog = videos(
            fetch(
                client,
                LOOKUP_URL,
                &[
                    ("id", id.as_str()),
                    ("entity", "musicVideo"),
                    ("limit", "50"),
                    ("country", COUNTRY),
                ],
            )
            .await,
        );
        if let Some(own) = own_video(&catalog, &artist, &song) {
            return Some(own);
        }
        if let Some(url) = pick_artist_video(&catalog, &song) {
            return Some(AppleVideo { url, is_own: false });
        }
    }
    None
}
