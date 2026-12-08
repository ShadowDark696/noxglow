use crate::contract::Track;
use crate::error::Result;
use serde_json::json;

const API: &str = "https://api.listenbrainz.org/1/submit-listens";

pub fn configured() -> bool {
    token().is_some()
}

fn token() -> Option<String> {
    super::keys::pick(
        &super::keys::get().listenbrainz_token,
        "NOXGLOW_LISTENBRAINZ_TOKEN",
    )
}

pub async fn now_playing(client: &reqwest::Client, track: &Track) -> Result<()> {
    submit(client, "playing_now", track).await
}

pub async fn listen(client: &reqwest::Client, track: &Track, listened_at: i64) -> Result<()> {
    submit_listen(client, track, listened_at, "single").await
}

async fn submit(client: &reqwest::Client, listen_type: &str, track: &Track) -> Result<()> {
    let Some(token) = token() else {
        return Ok(());
    };
    let payload = json!({
        "listen_type": listen_type,
        "payload": [{ "track_metadata": metadata(track) }]
    });
    let response = client
        .post(API)
        .header("Authorization", format!("Token {token}"))
        .json(&payload)
        .send()
        .await?
        .error_for_status()?;
    if !response.status().is_success() {
        tracing::warn!("listenbrainz rejected the update");
    }
    Ok(())
}

async fn submit_listen(
    client: &reqwest::Client,
    track: &Track,
    listened_at: i64,
    listen_type: &str,
) -> Result<()> {
    let Some(token) = token() else {
        return Ok(());
    };
    let payload = json!({
        "listen_type": listen_type,
        "payload": [{
            "listened_at": listened_at,
            "track_metadata": metadata(track)
        }]
    });
    client
        .post(API)
        .header("Authorization", format!("Token {token}"))
        .json(&payload)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

fn metadata(track: &Track) -> serde_json::Value {
    let mut info = json!({
        "artist_name": track.artist,
        "track_name": track.title
    });
    if !track.album.is_empty() {
        info["release_name"] = json!(track.album);
    }
    if track.duration_ms > 0 {
        info["additional_info"] = json!({ "duration_ms": track.duration_ms });
    }
    info
}

pub async fn validate(client: &reqwest::Client, token: &str) -> Result<String> {
    let body: serde_json::Value = client
        .get("https://api.listenbrainz.org/1/validate-token")
        .header("Authorization", format!("Token {token}"))
        .send()
        .await?
        .json()
        .await?;
    if body["valid"].as_bool() != Some(true) {
        return Err(crate::error::AppError::Message(
            "ListenBrainz says that token is not valid".into(),
        ));
    }
    Ok(body["user_name"].as_str().unwrap_or_default().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::SourceId;

    fn track() -> Track {
        Track {
            id: "x".into(),
            source: SourceId::Spotify,
            title: "Song".into(),
            artist: "Band".into(),
            album: "Album".into(),
            artwork_url: None,
            duration_ms: 200_000,
            explicit: false,
        }
    }

    #[test]
    fn the_payload_names_the_artist_and_the_song() {
        let payload = metadata(&track());
        assert_eq!(payload["artist_name"], "Band");
        assert_eq!(payload["track_name"], "Song");
        assert_eq!(payload["release_name"], "Album");
        assert_eq!(payload["additional_info"]["duration_ms"], 200_000);
    }

    #[test]
    fn a_track_without_an_album_leaves_the_release_out() {
        let mut song = track();
        song.album = String::new();
        assert!(metadata(&song).get("release_name").is_none());
    }

    #[test]
    fn a_track_without_a_duration_leaves_the_extra_info_out() {
        let mut song = track();
        song.duration_ms = 0;
        assert!(metadata(&song).get("additional_info").is_none());
    }
}
