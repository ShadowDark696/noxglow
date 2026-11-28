use crate::contract::ArtistPage;
use crate::error::{AppError, Result};
use crate::state::AppState;
use serde::Deserialize;
use std::sync::Arc;
use tauri::State;

const AUDIODB: &str = "https://www.theaudiodb.com/api/v1/json/2/search.php";
const SONGS: usize = 12;

#[derive(Debug, Deserialize)]
struct AudioDbResponse {
    #[serde(default)]
    artists: Option<Vec<AudioDbArtist>>,
}

#[derive(Debug, Deserialize)]
struct AudioDbArtist {
    #[serde(default, rename = "strBiographyEN")]
    biography: Option<String>,
}

#[tauri::command]
pub async fn artist_page(state: State<'_, Arc<AppState>>, name: String) -> Result<ArtistPage> {
    let state = state.inner().clone();
    let trimmed = artist_name(&name)?;
    let top_songs = crate::sources::itunes_search::artist_songs(&state.http, trimmed, SONGS)
        .await
        .unwrap_or_default();
    let albums = crate::sources::itunes_search::artist_albums(&state.http, trimmed)
        .await
        .unwrap_or_default();
    let image_url = top_songs
        .iter()
        .find_map(|track| track.artwork_url.clone())
        .filter(|url| !url.is_empty())
        .or_else(|| {
            albums
                .iter()
                .find(|album| !album.artwork_url.is_empty())
                .map(|album| album.artwork_url.clone())
        });
    let biography = biography(&state.http, trimmed).await;
    Ok(ArtistPage {
        name: trimmed.to_string(),
        bio: biography,
        image_url,
        top_songs,
        albums,
    })
}

fn artist_name(name: &str) -> Result<&str> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput("artist name is empty".into()));
    }
    Ok(trimmed)
}

async fn biography(client: &reqwest::Client, name: &str) -> Option<String> {
    let response = client
        .get(AUDIODB)
        .query(&[("s", name)])
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let payload: AudioDbResponse = response.json().await.ok()?;
    payload
        .artists?
        .into_iter()
        .find_map(|artist| artist.biography)
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artist_name_is_trimmed() {
        assert_eq!(artist_name("  Aurora  ").expect("valid name"), "Aurora");
    }

    #[test]
    fn blank_artist_name_is_rejected() {
        let error = artist_name("   ").expect_err("blank name");
        assert_eq!(error.code(), "invalid-input");
    }
}
