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

fn song_title(track: &Track) -> String {
    let artist = simple(&track.artist);
    let title = simple(&track.title);
    title
        .strip_prefix(&artist)
        .map(|rest| rest.trim().to_string())
        .filter(|rest| !rest.is_empty())
        .unwrap_or(title)
}

fn is_same_song(item_title: &str, wanted: &str) -> bool {
    let candidate = simple(item_title);
    !candidate.is_empty()
        && (candidate == wanted
            || wanted.starts_with(&format!("{candidate} "))
            || candidate.starts_with(&format!("{wanted} ")))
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
        .into_iter()
        .filter(|item| item.kind.as_deref() == Some("music-video") && item.preview_url.is_some())
        .collect()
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
    let wanted = song_title(track);
    let artist = lead_artist(&track.artist);
    if wanted.is_empty() || artist.is_empty() {
        return None;
    }
    let term = format!("{wanted} {artist}");
    let results = fetch(
        client,
        SEARCH_URL,
        &[
            ("term", term.as_str()),
            ("entity", "musicVideo"),
            ("limit", "15"),
            ("country", COUNTRY),
        ],
    )
    .await;
    let by_artist: Vec<&Item> = results
        .iter()
        .filter(|item| simple(item.artist_name.as_deref().unwrap_or_default()).contains(&artist))
        .collect();
    if let Some(own) = by_artist
        .iter()
        .find(|item| is_same_song(item.track_name.as_deref().unwrap_or_default(), &wanted))
    {
        return Some(AppleVideo {
            url: own.preview_url.clone()?,
            is_own: true,
        });
    }
    let artist_id = by_artist
        .iter()
        .find_map(|item| item.artist_id)?
        .to_string();
    let catalog = fetch(
        client,
        LOOKUP_URL,
        &[
            ("id", artist_id.as_str()),
            ("entity", "musicVideo"),
            ("limit", "50"),
            ("country", COUNTRY),
        ],
    )
    .await;
    if let Some(own) = catalog
        .iter()
        .find(|item| is_same_song(item.track_name.as_deref().unwrap_or_default(), &wanted))
    {
        return Some(AppleVideo {
            url: own.preview_url.clone()?,
            is_own: true,
        });
    }
    Some(AppleVideo {
        url: pick_artist_video(&catalog, &wanted)?,
        is_own: false,
    })
}
