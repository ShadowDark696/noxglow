use crate::contract::{Album, AlbumKind, Artist, SearchResult, SourceId, Track};
use crate::error::Result;
use serde::Deserialize;
use std::collections::HashSet;

const BASE: &str = "https://itunes.apple.com";

#[derive(Debug, Deserialize)]
struct Response {
    #[serde(default)]
    results: Vec<Item>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    #[serde(default)]
    wrapper_type: Option<String>,
    #[serde(default)]
    track_id: Option<u64>,
    #[serde(default)]
    collection_id: Option<u64>,
    #[serde(default)]
    track_name: Option<String>,
    #[serde(default)]
    collection_name: Option<String>,
    #[serde(default)]
    artist_name: Option<String>,
    #[serde(default)]
    artwork_url100: Option<String>,
    #[serde(default)]
    track_time_millis: Option<u64>,
    #[serde(default)]
    release_date: Option<String>,
    #[serde(default)]
    track_explicitness: Option<String>,
    #[serde(default)]
    track_count: Option<u32>,
}

pub async fn search(client: &reqwest::Client, query: &str) -> Result<SearchResult> {
    let songs = request(client, query, "song", 25).await?;
    let albums = request(client, query, "album", 8).await?;
    let mut tracks: Vec<Track> = songs.iter().filter_map(map_track).collect();
    let mut seen = HashSet::new();
    tracks.retain(|track| seen.insert(track.id.clone()));
    let mut album_list: Vec<Album> = albums.iter().filter_map(map_album).collect();
    let mut album_seen = HashSet::new();
    album_list.retain(|album| album_seen.insert(album.id.clone()));
    let mut artist_seen = HashSet::new();
    let artists: Vec<Artist> = songs
        .iter()
        .filter_map(|item| item.artist_name.clone())
        .filter(|name| !name.trim().is_empty() && artist_seen.insert(name.to_ascii_lowercase()))
        .map(|name| Artist {
            id: crate::art::cache::cache_key(&name),
            name,
            image_url: String::new(),
        })
        .collect();
    Ok(SearchResult {
        top: tracks,
        artists,
        albums: album_list,
    })
}

pub async fn artist_albums(client: &reqwest::Client, artist: &str) -> Result<Vec<Album>> {
    let items = request(client, artist, "album", 24).await?;
    let mut albums: Vec<Album> = items.iter().filter_map(map_album).collect();
    let mut seen = HashSet::new();
    albums.retain(|album| seen.insert(album.id.clone()));
    Ok(albums)
}

pub async fn up_next(client: &reqwest::Client, track: &Track) -> Result<Vec<Track>> {
    let items = request(client, &track.artist, "song", 25).await?;
    let mut queue: Vec<Track> = items
        .iter()
        .filter_map(map_track)
        .filter(|candidate| candidate.id != track.id)
        .filter(|candidate| crate::sources::same_artist(&track.artist, &candidate.artist))
        .collect();
    let mut seen = HashSet::new();
    queue.retain(|candidate| seen.insert(candidate.id.clone()));
    queue.truncate(12);
    Ok(queue)
}

pub async fn artist_songs(
    client: &reqwest::Client,
    artist: &str,
    limit: usize,
) -> Result<Vec<Track>> {
    let items = request(client, artist, "song", limit.clamp(1, 50)).await?;
    let wanted = artist.to_ascii_lowercase();
    let mut songs: Vec<Track> = items
        .iter()
        .filter_map(map_track)
        .filter(|track| track.artist.to_ascii_lowercase().contains(&wanted))
        .collect();
    let mut seen = HashSet::new();
    songs.retain(|track| seen.insert(track.id.clone()));
    Ok(songs)
}

pub async fn album_term(client: &reqwest::Client, album_id: &str) -> Option<String> {
    let id = album_id.trim_start_matches("itunes:");
    let response = client
        .get(format!("{BASE}/lookup"))
        .query(&[("id", id), ("country", "US")])
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let payload: Response = response.json().await.ok()?;
    let item = payload.results.into_iter().next()?;
    let title = item.collection_name?;
    Some(
        format!("{title} {}", item.artist_name.unwrap_or_default())
            .trim()
            .to_string(),
    )
}

pub async fn artwork_url(client: &reqwest::Client, track: &Track) -> Option<String> {
    let term = format!("{} {}", track.artist, track.title);
    let items = request(client, &term, "song", 1).await.ok()?;
    items.first().map(|item| artwork(&item.artwork_url100))
}

async fn request(
    client: &reqwest::Client,
    term: &str,
    entity: &str,
    limit: usize,
) -> Result<Vec<Item>> {
    let response = client
        .get(format!("{BASE}/search"))
        .query(&[
            ("term", term),
            ("media", "music"),
            ("entity", entity),
            ("limit", &limit.to_string()),
            ("country", "US"),
        ])
        .send()
        .await?
        .error_for_status()?;
    let payload: Response = response.json().await?;
    Ok(payload.results)
}

fn artwork(url: &Option<String>) -> String {
    url.as_ref()
        .map(|value| value.replace("100x100bb", "600x600bb"))
        .unwrap_or_default()
}

fn map_track(item: &Item) -> Option<Track> {
    if item.wrapper_type.as_deref() != Some("track") {
        return None;
    }
    let track_id = item.track_id?;
    let title = item
        .track_name
        .clone()
        .filter(|value| !value.trim().is_empty())?;
    Some(Track {
        id: format!("itunes:{track_id}"),
        source: SourceId::Apple,
        title,
        artist: item.artist_name.clone().unwrap_or_default(),
        album: item.collection_name.clone().unwrap_or_default(),
        artwork_url: Some(artwork(&item.artwork_url100)),
        duration_ms: item.track_time_millis.unwrap_or(0),
        explicit: item.track_explicitness.as_deref() == Some("explicit"),
    })
}

fn map_album(item: &Item) -> Option<Album> {
    if item.wrapper_type.as_deref() != Some("collection") {
        return None;
    }
    let collection_id = item.collection_id?;
    let title = item
        .collection_name
        .clone()
        .filter(|value| !value.trim().is_empty())?;
    let year = item
        .release_date
        .as_deref()
        .and_then(|value| value.get(..4))
        .and_then(|value| value.parse::<i32>().ok());
    let count = item.track_count.unwrap_or(0);
    let kind = if count <= 1 {
        AlbumKind::Single
    } else if count <= 6 {
        AlbumKind::Ep
    } else {
        AlbumKind::Album
    };
    Some(Album {
        id: format!("itunes:{collection_id}"),
        title,
        year,
        kind,
        artwork_url: artwork(&item.artwork_url100),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn item(value: serde_json::Value) -> Item {
        serde_json::from_value(value).expect("item")
    }

    #[test]
    fn artwork_is_served_at_six_hundred() {
        assert_eq!(
            artwork(&Some("https://is1.test/100x100bb.jpg".into())),
            "https://is1.test/600x600bb.jpg"
        );
        assert_eq!(artwork(&None), "");
    }

    #[test]
    fn only_tracks_become_songs() {
        let track = map_track(&item(json!({
            "wrapperType": "track",
            "trackId": 1440833098,
            "trackName": "Never Gonna Give You Up",
            "artistName": "Rick Astley",
            "collectionName": "Whenever You Need Somebody",
            "artworkUrl100": "https://is1.test/100x100bb.jpg",
            "trackTimeMillis": 213000,
            "trackExplicitness": "notExplicit"
        })))
        .expect("track");
        assert_eq!(track.id, "itunes:1440833098");
        assert_eq!(track.duration_ms, 213_000);
        assert!(!track.explicit);
        assert_eq!(
            track.artwork_url.as_deref(),
            Some("https://is1.test/600x600bb.jpg")
        );

        let collection = item(json!({
            "wrapperType": "collection",
            "collectionId": 1,
            "collectionName": "Album"
        }));
        assert!(map_track(&collection).is_none());
        assert!(map_track(&item(json!({"wrapperType": "track"}))).is_none());
    }

    #[test]
    fn album_kind_follows_the_track_count() {
        let album = |count: u32| {
            map_album(&item(json!({
                "wrapperType": "collection",
                "collectionId": 7,
                "collectionName": "Record",
                "releaseDate": "2004-05-01T07:00:00Z",
                "trackCount": count
            })))
            .expect("album")
        };
        assert_eq!(album(1).kind, AlbumKind::Single);
        assert_eq!(album(4).kind, AlbumKind::Ep);
        assert_eq!(album(12).kind, AlbumKind::Album);
        assert_eq!(album(12).year, Some(2004));
    }
}
