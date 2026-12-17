use crate::error::{AppError, Result};
use crate::state::AppState;
use base64::Engine;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::time::Duration;

const REDIRECT_PORT: u16 = 43821;
const SCOPES: &str = "user-read-playback-state user-modify-playback-state playlist-read-private";

#[derive(Debug, Deserialize)]
struct TokenPayload {
    #[serde(default)]
    access_token: String,
    #[serde(default)]
    refresh_token: String,
    #[serde(default)]
    expires_in: i64,
}

#[derive(Debug, Deserialize)]
struct Callback {
    #[serde(default)]
    code: String,
    #[serde(default)]
    state: String,
}

pub fn client_id() -> Result<String> {
    std::env::var("NOXGLOW_SPOTIFY_CLIENT_ID")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::NotConfigured("set NOXGLOW_SPOTIFY_CLIENT_ID".into()))
}

pub fn redirect_uri() -> String {
    format!("http://127.0.0.1:{REDIRECT_PORT}/callback")
}

fn random_string(length: usize) -> String {
    let mut value = String::new();
    while value.len() < length {
        value.push_str(&uuid::Uuid::new_v4().simple().to_string());
    }
    value.truncate(length);
    value
}

fn encode(value: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(value)
}

pub async fn authorize(state: &AppState, config_dir: &Path) -> Result<()> {
    let client_id = client_id()?;
    let verifier = random_string(64);
    let challenge = encode(Sha256::digest(verifier.as_bytes()).as_slice());
    let csrf = random_string(24);
    let url = format!(
        "https://accounts.spotify.com/authorize?response_type=code&client_id={}&redirect_uri={}&code_challenge_method=S256&code_challenge={}&state={}&scope={}",
        urlencode(&client_id),
        urlencode(&redirect_uri()),
        challenge,
        csrf,
        urlencode(SCOPES)
    );
    super::open_external(&url)?;
    let code = wait_for_callback(&csrf).await?;
    let payload = exchange_code(&state.http, &code, &verifier).await?;
    if payload.refresh_token.is_empty() {
        return Err(AppError::Message(
            "spotify did not return a refresh token".into(),
        ));
    }
    store_refresh_token(config_dir, &payload.refresh_token)?;
    super::spotify::cache_access(state, &payload.access_token, payload.expires_in);
    Ok(())
}

async fn wait_for_callback(expected_state: &str) -> Result<String> {
    use axum::extract::Query;
    use axum::routing::get;
    use axum::Router;

    let (sender, receiver) = tokio::sync::oneshot::channel::<String>();
    let sender = std::sync::Arc::new(tokio::sync::Mutex::new(Some(sender)));
    let expected = expected_state.to_string();
    let handler = {
        let sender = sender.clone();
        move |Query(callback): Query<Callback>| {
            let sender = sender.clone();
            let expected = expected.clone();
            async move {
                if callback.state != expected || callback.code.is_empty() {
                    return "<html><body>Spotify authorization failed.</body></html>";
                }
                if let Some(slot) = sender.lock().await.take() {
                    let _ = slot.send(callback.code);
                }
                "<html><body>Noxglow is linked to Spotify. You can close this window.</body></html>"
            }
        }
    };
    let app = Router::new().route("/callback", get(handler));
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", REDIRECT_PORT))
        .await
        .map_err(|error| AppError::Message(format!("spotify callback port busy: {error}")))?;
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let result = tokio::time::timeout(Duration::from_secs(180), receiver).await;
    server.abort();
    match result {
        Ok(Ok(code)) => Ok(code),
        _ => Err(AppError::Message("spotify authorization timed out".into())),
    }
}

async fn exchange_code(
    client: &reqwest::Client,
    code: &str,
    verifier: &str,
) -> Result<TokenPayload> {
    let response = client
        .post("https://accounts.spotify.com/api/token")
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &redirect_uri()),
            ("client_id", &client_id()?),
            ("code_verifier", verifier),
        ])
        .send()
        .await?
        .error_for_status()?;
    Ok(response.json().await?)
}

pub async fn access_token(state: &AppState) -> Result<String> {
    let now = crate::state::now_ms();
    if let Ok(slot) = state.spotify_token.lock() {
        if let Some((token, expires_at)) = slot.as_ref() {
            if *expires_at > now + 30_000 {
                return Ok(token.clone());
            }
        }
    }
    let refresh = load_refresh_token(&state.config_dir)?;
    let response = state
        .http
        .post("https://accounts.spotify.com/api/token")
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", &refresh),
            ("client_id", &client_id()?),
        ])
        .send()
        .await?
        .error_for_status()?;
    let payload: TokenPayload = response.json().await?;
    if payload.access_token.is_empty() {
        return Err(AppError::Message("spotify refresh failed".into()));
    }
    super::spotify::cache_access(state, &payload.access_token, payload.expires_in);
    Ok(payload.access_token)
}

fn store_refresh_token(config_dir: &Path, token: &str) -> Result<()> {
    crate::integrations::keys::save_spotify_token(token);
    let saved = crate::integrations::keys::spotify_token();
    let path = config_dir.join("spotify-token");
    if !saved.is_empty() && saved == token.trim() {
        let _ = std::fs::remove_file(&path);
        return Ok(());
    }
    std::fs::write(&path, token)?;
    restrict(&path);
    Ok(())
}

fn restrict(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

fn load_refresh_token(config_dir: &Path) -> Result<String> {
    let saved = crate::integrations::keys::spotify_token();
    if !saved.is_empty() {
        return Ok(saved);
    }
    let path = config_dir.join("spotify-token");
    let legacy = std::fs::read_to_string(&path)?.trim().to_string();
    if legacy.is_empty() {
        return Ok(legacy);
    }
    crate::integrations::keys::save_spotify_token(&legacy);
    if crate::integrations::keys::spotify_token() == legacy {
        let _ = std::fs::remove_file(&path);
        tracing::info!("spotify refresh token moved to the system keyring");
    }
    Ok(legacy)
}

pub fn urlencode(value: &str) -> String {
    percent_encoding::utf8_percent_encode(value, percent_encoding::NON_ALPHANUMERIC).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pkce_challenge_matches_the_reference_vector() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = encode(Sha256::digest(verifier.as_bytes()).as_slice());
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn the_redirect_uri_is_local_and_the_query_is_escaped() {
        assert_eq!(redirect_uri(), "http://127.0.0.1:43821/callback");
        assert_eq!(urlencode("a b&c=d"), "a%20b%26c%3Dd");
    }
}
