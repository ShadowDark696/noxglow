use crate::contract::Track;
use crate::error::Result;

const API: &str = "https://ws.audioscrobbler.com/2.0/";

pub fn configured() -> bool {
    api_key().is_some() && api_secret().is_some() && session_key().is_some()
}

fn api_key() -> Option<String> {
    std::env::var("NOXGLOW_LASTFM_API_KEY")
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn api_secret() -> Option<String> {
    std::env::var("NOXGLOW_LASTFM_API_SECRET")
        .ok()
        .filter(|value| !value.trim().is_empty())
}

fn session_key() -> Option<String> {
    std::env::var("NOXGLOW_LASTFM_SESSION")
        .ok()
        .filter(|value| !value.trim().is_empty())
}

pub async fn now_playing(client: &reqwest::Client, track: &Track) -> Result<()> {
    let mut params = base_params("track.updateNowPlaying", track);
    sign(&mut params)?;
    send(client, params).await
}

pub async fn scrobble(client: &reqwest::Client, track: &Track, started_at: i64) -> Result<()> {
    let mut params = base_params("track.scrobble", track);
    params.push(("timestamp".into(), started_at.to_string()));
    sign(&mut params)?;
    send(client, params).await
}

fn base_params(method: &str, track: &Track) -> Vec<(String, String)> {
    let mut params = vec![
        ("method".into(), method.into()),
        ("api_key".into(), api_key().unwrap_or_default()),
        ("sk".into(), session_key().unwrap_or_default()),
        ("artist".into(), track.artist.clone()),
        ("track".into(), track.title.clone()),
        ("format".into(), "json".into()),
    ];
    if !track.album.is_empty() {
        params.push(("album".into(), track.album.clone()));
    }
    if track.duration_ms > 0 {
        params.push(("duration".into(), (track.duration_ms / 1000).to_string()));
    }
    params
}

fn sign(params: &mut Vec<(String, String)>) -> Result<()> {
    let secret = api_secret().unwrap_or_default();
    let mut sorted = params.clone();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let payload: String = sorted
        .iter()
        .map(|(key, value)| format!("{key}{value}"))
        .collect::<String>()
        + &secret;
    let digest = md5::compute(payload.as_bytes());
    params.push(("api_sig".into(), format!("{digest:x}")));
    Ok(())
}

async fn send(client: &reqwest::Client, params: Vec<(String, String)>) -> Result<()> {
    let response = client
        .post(API)
        .form(&params)
        .send()
        .await?
        .error_for_status()?;
    let status = response.status();
    if !status.is_success() {
        tracing::warn!(%status, "lastfm rejected the update");
    }
    Ok(())
}
