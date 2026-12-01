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
    collection_id: Option<u64>,
    #[serde(default)]
    artwork_url100: Option<String>,
    #[serde(default)]
    preview_url: Option<String>,
}

#[derive(Default)]
pub struct AppleMatch {
    pub own_video: Option<String>,
    pub artist_video: Option<String>,
    pub album_id: Option<String>,
    pub artist_id: Option<String>,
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

pub fn primary_artist(artist: &str) -> &str {
    let lower = artist.to_ascii_lowercase();
    let cut = [",", " & ", " feat.", " ft.", " x ", " with ", " y "]
        .iter()
        .filter_map(|separator| lower.find(separator))
        .min()
        .unwrap_or(lower.len());
    artist[..cut].trim()
}

fn lead_artist(artist: &str) -> String {
    simple(primary_artist(artist))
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

fn own_video(items: &[Item], artist: &str, song: &str) -> Option<String> {
    items
        .iter()
        .find(|item| {
            is_by(item, artist)
                && is_same_song(item.track_name.as_deref().unwrap_or_default(), song)
        })?
        .preview_url
        .clone()
}

async fn album_id(client: &reqwest::Client, artist: &str, song: &str) -> Option<String> {
    search(client, &format!("{song} {artist}"), "song")
        .await
        .iter()
        .filter(|item| item.kind.as_deref() == Some("song") && is_by(item, artist))
        .find(|item| is_same_song(item.track_name.as_deref().unwrap_or_default(), song))?
        .collection_id
        .map(|id| id.to_string())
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

pub async fn find(client: &reqwest::Client, track: &Track) -> Option<AppleMatch> {
    for (artist, song) in song_parts(track) {
        let found = videos(search(client, &format!("{song} {artist}"), "musicVideo").await);
        if let Some(url) = own_video(&found, &artist, &song) {
            return Some(AppleMatch {
                own_video: Some(url),
                ..AppleMatch::default()
            });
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
        if let Some(url) = own_video(&catalog, &artist, &song) {
            return Some(AppleMatch {
                own_video: Some(url),
                ..AppleMatch::default()
            });
        }
        return Some(AppleMatch {
            own_video: None,
            artist_video: pick_artist_video(&catalog, &song),
            album_id: album_id(client, &artist, &song).await,
            artist_id: Some(id),
        });
    }
    None
}

pub async fn artwork(client: &reqwest::Client, track: &Track) -> Option<String> {
    for (artist, song) in song_parts(track) {
        let found = search(client, &format!("{song} {artist}"), "song").await;
        let matched = found
            .iter()
            .filter(|item| item.kind.as_deref() == Some("song") && is_by(item, &artist))
            .find(|item| is_same_song(item.track_name.as_deref().unwrap_or_default(), &song));
        if let Some(url) = matched.and_then(|item| item.artwork_url100.as_deref()) {
            return Some(url.replace("100x100bb", "600x600bb"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_artist_cuts_collaborators() {
        assert_eq!(primary_artist("Tove Lo y Grand Theft Auto VI"), "Tove Lo");
        assert_eq!(primary_artist("A & B"), "A");
        assert_eq!(primary_artist("Solo Artist"), "Solo Artist");
    }

    #[test]
    fn song_parts_split_artist_from_title() {
        let track = Track {
            id: "x".into(),
            source: crate::contract::SourceId::Ytmusic,
            title: "Artist - Song".into(),
            artist: "Artist".into(),
            album: String::new(),
            artwork_url: None,
            duration_ms: 0,
            explicit: false,
        };
        let parts = song_parts(&track);
        assert!(parts.contains(&("artist".into(), "song".into())));
    }
}
