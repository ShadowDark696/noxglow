use crate::contract::{IntegrationsReady, RemoteInfo};
use crate::error::{AppError, Result};
use crate::integrations::{keys, lastfm, listenbrainz};
use crate::state::AppState;
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn remote_info(app: AppHandle) -> RemoteInfo {
    crate::remote::info(&app)
}

#[tauri::command]
pub fn integrations_ready() -> IntegrationsReady {
    crate::integrations::ready()
}

fn field(values: &HashMap<String, String>, name: &str) -> String {
    values
        .get(name)
        .map(|value| value.trim().to_string())
        .unwrap_or_default()
}

#[tauri::command]
pub async fn integration_save(
    state: State<'_, Arc<AppState>>,
    service: String,
    values: HashMap<String, String>,
) -> Result<IntegrationsReady> {
    match service.as_str() {
        "discord" => {
            let id = field(&values, "appId");
            if !id.is_empty() && !id.chars().all(|letter| letter.is_ascii_digit()) {
                return Err(AppError::InvalidInput(
                    "the Application ID is only numbers".into(),
                ));
            }
            keys::update(|keys| keys.discord_app_id = id)?;
        }
        "listenbrainz" => {
            let token = field(&values, "token");
            let user = listenbrainz::validate(&state.http, &token).await?;
            keys::update(|keys| {
                keys.listenbrainz_token = token;
                keys.listenbrainz_user = user;
            })?;
        }
        "lastfm" => {
            let key = field(&values, "apiKey");
            let secret = field(&values, "apiSecret");
            if key.len() != 32 || secret.len() != 32 {
                return Err(AppError::InvalidInput(
                    "API key and shared secret have 32 characters each".into(),
                ));
            }
            keys::update(|keys| {
                keys.lastfm_key = key;
                keys.lastfm_secret = secret;
                keys.lastfm_session.clear();
                keys.lastfm_user.clear();
            })?;
        }
        other => return Err(AppError::UnknownSource(other.into())),
    }
    Ok(crate::integrations::ready())
}

#[tauri::command]
pub fn integration_forget(service: String) -> Result<IntegrationsReady> {
    keys::update(|keys| match service.as_str() {
        "discord" => keys.discord_app_id.clear(),
        "listenbrainz" => {
            keys.listenbrainz_token.clear();
            keys.listenbrainz_user.clear();
        }
        _ => {
            keys.lastfm_session.clear();
            keys.lastfm_user.clear();
        }
    })?;
    Ok(crate::integrations::ready())
}

#[tauri::command]
pub async fn lastfm_login_start(state: State<'_, Arc<AppState>>) -> Result<()> {
    let saved = keys::get();
    let url = lastfm::begin_login(&state.http, &saved.lastfm_key, &saved.lastfm_secret).await?;
    open_web(url)
}

#[tauri::command]
pub async fn lastfm_login_finish(state: State<'_, Arc<AppState>>) -> Result<IntegrationsReady> {
    let saved = keys::get();
    let (user, session) =
        lastfm::finish_login(&state.http, &saved.lastfm_key, &saved.lastfm_secret).await?;
    keys::update(|keys| {
        keys.lastfm_user = user;
        keys.lastfm_session = session;
    })?;
    Ok(crate::integrations::ready())
}

#[tauri::command]
pub fn open_web(url: String) -> Result<()> {
    if !url.starts_with("https://") {
        return Err(AppError::InvalidInput("only https links".into()));
    }
    #[cfg(target_os = "windows")]
    std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", &url])
        .spawn()?;
    #[cfg(target_os = "macos")]
    std::process::Command::new("open").arg(&url).spawn()?;
    #[cfg(all(unix, not(target_os = "macos")))]
    std::process::Command::new("xdg-open").arg(&url).spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_values_are_trimmed() {
        let mut values = HashMap::new();
        values.insert("token".to_string(), "  abc  ".to_string());
        assert_eq!(field(&values, "token"), "abc");
    }

    #[test]
    fn missing_field_is_empty() {
        assert_eq!(field(&HashMap::new(), "token"), "");
    }

    #[test]
    fn plain_http_links_are_rejected() {
        let error = open_web("http://example.com".into()).expect_err("http link");
        assert_eq!(error.code(), "invalid-input");
    }

    #[test]
    fn local_links_are_rejected() {
        assert!(open_web("file:///C:/Windows".into()).is_err());
    }
}
