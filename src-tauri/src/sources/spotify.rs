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

#[cfg(test)]
mod tests {
    use super::*;

    fn search_payload(text: &str) -> SearchPayload {
        serde_json::from_str(text).expect("search payload")
    }

    fn album(text: &str) -> Album {
        map_album(serde_json::from_str(text).expect("album object"))
    }

    #[test]
    fn tracks_without_an_id_or_a_name_are_dropped() {
        let found = search_payload(
            r#"{"tracks":{"items":[
                {"id":"1","name":"Uno","duration_ms":210000,"explicit":true,"artists":[{"name":"Ana"}],"album":{"name":"Disco","images":[{"url":"https://art"}]}},
                {"id":"","name":"Sin id"},
                {"id":"2","name":""}
            ]}}"#,
        );
        let tracks: Vec<Track> = found
            .tracks
            .expect("tracks")
            .items
            .into_iter()
            .filter_map(map_track)
            .collect();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].id, "spotify:1");
        assert_eq!(tracks[0].artist, "Ana");
        assert_eq!(tracks[0].album, "Disco");
        assert_eq!(tracks[0].duration_ms, 210_000);
        assert!(tracks[0].explicit);
        assert_eq!(tracks[0].artwork_url.as_deref(), Some("https://art"));
    }

    #[test]
    fn a_track_without_an_album_has_no_artwork() {
        let found = search_payload(r#"{"tracks":{"items":[{"id":"9","name":"Nueve"}]}}"#);
        let track = found
            .tracks
            .expect("tracks")
            .items
            .into_iter()
            .filter_map(map_track)
            .next()
            .expect("track");
        assert_eq!(track.album, "");
        assert_eq!(track.artist, "");
        assert_eq!(track.artwork_url, None);
    }

    #[test]
    fn an_empty_search_payload_has_no_sections() {
        let found = search_payload("{}");
        assert!(found.tracks.is_none());
        assert!(found.albums.is_none());
        assert!(found.artists.is_none());
    }

    #[test]
    fn album_kind_follows_the_type_and_the_track_count() {
        let single = album(r#"{"id":"1","name":"Sencillo","album_type":"single"}"#);
        assert_eq!(single.kind, AlbumKind::Single);
        let compilation = album(
            r#"{"id":"2","name":"Grandes exitos","album_type":"compilation","total_tracks":3}"#,
        );
        assert_eq!(compilation.kind, AlbumKind::Album);
        let short = album(r#"{"id":"3","name":"Corto","album_type":"album","total_tracks":4}"#);
        assert_eq!(short.kind, AlbumKind::Ep);
        let long = album(r#"{"id":"4","name":"Largo","album_type":"album","total_tracks":12}"#);
        assert_eq!(long.kind, AlbumKind::Album);
    }

    #[test]
    fn the_year_comes_from_the_release_date() {
        let dated = album(r#"{"id":"1","name":"A","release_date":"1998-07-21"}"#);
        assert_eq!(dated.year, Some(1998));
        assert_eq!(dated.id, "spotify:1");
        assert_eq!(dated.title, "A");
        assert_eq!(dated.artwork_url, "");
        assert_eq!(album(r#"{"id":"1","name":"A"}"#).year, None);
        assert_eq!(
            album(r#"{"id":"1","name":"A","release_date":"unknown"}"#).year,
            None
        );
    }
}
