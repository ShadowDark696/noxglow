use crate::contract::{Album, AlbumKind, Artist, SearchResult, SourceId, Track};
use crate::error::{AppError, Result};
use crate::state::{now_ms, AppState};
use serde::Deserialize;

const API: &str = "https://api.spotify.com/v1";

#[derive(Debug, Deserialize)]
struct Image {
    #[serde(default)]
    url: String,
}

#[derive(Debug, Deserialize)]
struct ArtistObject {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    images: Vec<Image>,
}

#[derive(Debug, Deserialize)]
struct AlbumObject {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    release_date: Option<String>,
    #[serde(default)]
    album_type: Option<String>,
    #[serde(default)]
    total_tracks: Option<u32>,
    #[serde(default)]
    images: Vec<Image>,
}

#[derive(Debug, Deserialize)]
struct TrackObject {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    duration_ms: u64,
    #[serde(default)]
    explicit: bool,
    #[serde(default)]
    artists: Vec<ArtistObject>,
    #[serde(default)]
    album: Option<AlbumObject>,
}

#[derive(Debug, Deserialize)]
struct SearchPayload {
    #[serde(default)]
    tracks: Option<TrackPage>,
    #[serde(default)]
    artists: Option<ArtistPage>,
    #[serde(default)]
    albums: Option<AlbumPage>,
}

#[derive(Debug, Deserialize)]
struct TrackPage {
    #[serde(default)]
    items: Vec<TrackObject>,
}

#[derive(Debug, Deserialize)]
struct ArtistPage {
    #[serde(default)]
    items: Vec<ArtistObject>,
}

#[derive(Debug, Deserialize)]
struct AlbumPage {
    #[serde(default)]
    items: Vec<AlbumObject>,
}

pub fn cache_access(state: &AppState, token: &str, expires_in: i64) {
    if let Ok(mut slot) = state.spotify_token.lock() {
        *slot = Some((token.to_string(), now_ms() + expires_in.max(0) * 1000));
    }
}

pub async fn authorize(state: &AppState) -> Result<()> {
    super::spotify_auth::authorize(state, &state.config_dir).await
}

pub async fn search(state: &AppState, query: &str) -> Result<SearchResult> {
    let token = super::spotify_auth::access_token(state).await?;
    let response = state
        .http
        .get(format!("{API}/search"))
        .bearer_auth(token)
        .query(&[
            ("q", query),
            ("type", "track,artist,album"),
            ("limit", "20"),
        ])
        .send()
        .await?
        .error_for_status()?;
    let payload: SearchPayload = response.json().await?;
    let top = payload
        .tracks
        .map(|page| page.items.into_iter().filter_map(map_track).collect())
        .unwrap_or_default();
    let albums = payload
        .albums
        .map(|page| page.items.into_iter().map(map_album).collect())
        .unwrap_or_default();
    let artists = payload
        .artists
        .map(|page| {
            page.items
                .into_iter()
                .map(|artist| Artist {
                    id: format!("spotify:{}", artist.id),
                    name: artist.name,
                    image_url: artist
                        .images
                        .first()
                        .map(|image| image.url.clone())
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(SearchResult {
        top,
        artists,
        albums,
    })
}

pub async fn artist_albums(state: &AppState, artist: &str) -> Result<Vec<Album>> {
    let token = super::spotify_auth::access_token(state).await?;
    let response = state
        .http
        .get(format!("{API}/search"))
        .bearer_auth(&token)
        .query(&[("q", artist), ("type", "artist"), ("limit", "1")])
        .send()
        .await?
        .error_for_status()?;
    let payload: SearchPayload = response.json().await?;
    let Some(artist_id) = payload
        .artists
        .and_then(|page| page.items.into_iter().next())
        .map(|value| value.id)
        .filter(|value| !value.is_empty())
    else {
        return Ok(Vec::new());
    };
    let response = state
        .http
        .get(format!("{API}/artists/{artist_id}/albums"))
        .bearer_auth(token)
        .query(&[("include_groups", "album,single"), ("limit", "24")])
        .send()
        .await?
        .error_for_status()?;
    let payload: AlbumPage = response.json().await?;
    Ok(payload.items.into_iter().map(map_album).collect())
}

pub async fn up_next(state: &AppState, track: &Track) -> Result<Vec<Track>> {
    let result = search(state, &track.artist).await?;
    Ok(result
        .top
        .into_iter()
        .filter(|candidate| candidate.id != track.id)
        .take(12)
        .collect())
}

pub async fn playlist_tracks(state: &AppState, playlist_id: &str) -> Result<Vec<Track>> {
    let token = super::spotify_auth::access_token(state).await?;
    let response = state
        .http
        .get(format!("{API}/playlists/{playlist_id}/tracks"))
        .bearer_auth(token)
        .query(&[("limit", "100")])
        .send()
        .await?;
    if !response.status().is_success() {
        return Err(AppError::Message("spotify playlist unavailable".into()));
    }
    #[derive(Deserialize)]
    struct Page {
        #[serde(default)]
        items: Vec<Entry>,
    }
    #[derive(Deserialize)]
    struct Entry {
        #[serde(default)]
        track: Option<TrackObject>,
    }
    let payload: Page = response.json().await?;
    Ok(payload
        .items
        .into_iter()
        .filter_map(|entry| entry.track)
        .filter_map(map_track)
        .collect())
}

fn map_track(track: TrackObject) -> Option<Track> {
    if track.id.is_empty() || track.name.is_empty() {
        return None;
    }
    let artist = track
        .artists
        .first()
        .map(|value| value.name.clone())
        .unwrap_or_default();
    let album = track
        .album
        .as_ref()
        .map(|value| value.name.clone())
        .unwrap_or_default();
    let artwork_url = track
        .album
        .as_ref()
        .and_then(|value| value.images.first())
        .map(|image| image.url.clone());
    Some(Track {
        id: format!("spotify:{}", track.id),
        source: SourceId::Spotify,
        title: track.name,
        artist,
        album,
        artwork_url,
        duration_ms: track.duration_ms,
        explicit: track.explicit,
    })
}

fn map_album(album: AlbumObject) -> Album {
    let kind = match album.album_type.as_deref() {
        Some("single") => AlbumKind::Single,
        Some("compilation") => AlbumKind::Album,
        _ => {
            if album.total_tracks.unwrap_or(0) <= 6 {
                AlbumKind::Ep
            } else {
                AlbumKind::Album
            }
        }
    };
    Album {
        id: format!("spotify:{}", album.id),
        title: album.name,
        year: album
            .release_date
            .as_deref()
            .and_then(|value| value.get(..4))
            .and_then(|value| value.parse::<i32>().ok()),
        kind,
        artwork_url: album
            .images
            .first()
            .map(|image| image.url.clone())
            .unwrap_or_default(),
    }
}
