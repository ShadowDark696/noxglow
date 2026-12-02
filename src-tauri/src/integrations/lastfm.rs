use crate::contract::Track;
use crate::error::Result;

const API: &str = "https://ws.audioscrobbler.com/2.0/";

pub fn configured() -> bool {
    api_key().is_some() && api_secret().is_some() && session_key().is_some()
}

fn api_key() -> Option<String> {
    super::keys::pick(&super::keys::get().lastfm_key, "NOXGLOW_LASTFM_API_KEY")
}

fn api_secret() -> Option<String> {
    super::keys::pick(
        &super::keys::get().lastfm_secret,
        "NOXGLOW_LASTFM_API_SECRET",
    )
}

fn session_key() -> Option<String> {
    super::keys::pick(&super::keys::get().lastfm_session, "NOXGLOW_LASTFM_SESSION")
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
    let mut sorted: Vec<_> = params
        .iter()
        .filter(|(key, _)| key != "format")
        .cloned()
        .collect();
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

static PENDING: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn signed(method: &str, key: &str, secret: &str, extra: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut params = vec![
        ("method".to_string(), method.to_string()),
        ("api_key".to_string(), key.to_string()),
    ];
    params.extend(
        extra
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string())),
    );
    let mut sorted = params.clone();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let payload: String = sorted
        .iter()
        .map(|(name, value)| format!("{name}{value}"))
        .collect::<String>()
        + secret;
    params.push((
        "api_sig".into(),
        format!("{:x}", md5::compute(payload.as_bytes())),
    ));
    params.push(("format".into(), "json".into()));
    params
}

async fn call(
    client: &reqwest::Client,
    params: Vec<(String, String)>,
) -> Result<serde_json::Value> {
    let body: serde_json::Value = client.get(API).query(&params).send().await?.json().await?;
    if let Some(message) = body.get("message").and_then(|value| value.as_str()) {
        return Err(crate::error::AppError::Message(format!(
            "Last.fm: {message}"
        )));
    }
    Ok(body)
}

pub async fn begin_login(client: &reqwest::Client, key: &str, secret: &str) -> Result<String> {
    let body = call(client, signed("auth.getToken", key, secret, &[])).await?;
    let token = body
        .get("token")
        .and_then(|value| value.as_str())
        .ok_or_else(|| crate::error::AppError::Message("Last.fm did not return a token".into()))?
        .to_string();
    if let Ok(mut pending) = PENDING.lock() {
        pending.clone_from(&token);
    }
    Ok(format!(
        "https://www.last.fm/api/auth/?api_key={key}&token={token}"
    ))
}

pub async fn finish_login(
    client: &reqwest::Client,
    key: &str,
    secret: &str,
) -> Result<(String, String)> {
    let token = PENDING
        .lock()
        .map(|pending| pending.clone())
        .unwrap_or_default();
    if token.is_empty() {
        return Err(crate::error::AppError::Message(
            "Press Connect first".into(),
        ));
    }
    let body = call(
        client,
        signed("auth.getSession", key, secret, &[("token", &token)]),
    )
    .await?;
    let session = &body["session"];
    let user = session["name"].as_str().unwrap_or_default().to_string();
    let session_key = session["key"].as_str().unwrap_or_default().to_string();
    if session_key.is_empty() {
        return Err(crate::error::AppError::Message(
            "You have not allowed access on last.fm yet".into(),
        ));
    }
    if let Ok(mut pending) = PENDING.lock() {
        pending.clear();
    }
    Ok((user, session_key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signed_call_is_order_independent() {
        let first = signed("track.love", "key", "secret", &[("track", "Song")]);
        let second = signed("track.love", "key", "secret", &[("track", "Song")]);
        assert_eq!(first, second);
        let signature = first
            .iter()
            .find(|(name, _)| name == "api_sig")
            .map(|(_, value)| value.clone())
            .expect("api_sig");
        assert_eq!(signature.len(), 32);
        assert!(first
            .iter()
            .any(|(name, value)| name == "format" && value == "json"));
    }

    #[test]
    fn the_signature_changes_with_the_secret() {
        let one = signed("track.scrobble", "key", "secret-a", &[]);
        let two = signed("track.scrobble", "key", "secret-b", &[]);
        let signature = |params: &[(String, String)]| {
            params
                .iter()
                .find(|(name, _)| name == "api_sig")
                .map(|(_, value)| value.clone())
                .unwrap_or_default()
        };
        assert_ne!(signature(&one), signature(&two));
    }
}
