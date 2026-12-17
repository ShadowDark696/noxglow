use crate::contract::UpdateInfo;
use crate::error::{AppError, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Updater, UpdaterExt};
use url::Url;

const ENV_ENDPOINT: &str = "NOXGLOW_UPDATE_ENDPOINT";
const CONFIG_FILE: &str = "updater.json";

#[derive(Debug, Default, Deserialize)]
struct UpdaterConfig {
    #[serde(default)]
    endpoint: String,
}

fn configured_from_env(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn configured_from_config(raw: &str) -> Option<String> {
    let config: UpdaterConfig = serde_json::from_str(raw).ok()?;
    let trimmed = config.endpoint.trim().to_string();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed)
}

fn endpoint_file(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join(CONFIG_FILE))
}

fn configured_endpoint(app: &AppHandle) -> Option<String> {
    if let Some(value) = configured_from_env(std::env::var(ENV_ENDPOINT).ok()) {
        return Some(value);
    }
    let raw = std::fs::read_to_string(endpoint_file(app)?).ok()?;
    configured_from_config(&raw)
}

fn parse_endpoint(raw: &str) -> Result<Url> {
    Url::parse(raw)
        .map_err(|error| AppError::InvalidInput(format!("invalid update endpoint: {error}")))
}

fn build_updater(app: &AppHandle, endpoint: Option<&str>) -> Result<Updater> {
    let builder = app.updater_builder();
    let builder = match endpoint {
        Some(raw) => builder
            .endpoints(vec![parse_endpoint(raw)?])
            .map_err(|error| AppError::Message(format!("invalid update endpoint: {error}")))?,
        None => builder,
    };
    builder
        .build()
        .map_err(|error| AppError::Message(format!("updater unavailable: {error}")))
}

fn updater(app: &AppHandle) -> Result<Updater> {
    let endpoint = configured_endpoint(app);
    build_updater(app, endpoint.as_deref())
}

fn is_store_path(path: &Path) -> bool {
    path.components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case("WindowsApps"))
}

fn store_managed() -> bool {
    cfg!(windows)
        && std::env::current_exe()
            .map(|path| is_store_path(&path))
            .unwrap_or(false)
}

fn nothing_new(current: &str) -> UpdateInfo {
    UpdateInfo {
        current: current.to_string(),
        latest: current.to_string(),
        available: false,
        notes: None,
        url: None,
    }
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<UpdateInfo> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    if store_managed() {
        return Ok(nothing_new(&current));
    }
    let updater = updater(&app)?;
    let update = updater
        .check()
        .await
        .map_err(|error| AppError::Message(format!("update check failed: {error}")))?;
    let Some(update) = update else {
        return Ok(nothing_new(&current));
    };
    let notes = update
        .body
        .clone()
        .map(|body| body.trim().to_string())
        .filter(|body| !body.is_empty());
    Ok(UpdateInfo {
        current,
        latest: update.version.clone(),
        available: true,
        notes,
        url: None,
    })
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<bool> {
    if store_managed() {
        return Ok(false);
    }
    let updater = updater(&app)?;
    let update = updater
        .check()
        .await
        .map_err(|error| AppError::Message(format!("update check failed: {error}")))?;
    let Some(update) = update else {
        return Ok(false);
    };
    tracing::info!(version = %update.version, "installing signed update");
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|error| AppError::Message(format!("update install failed: {error}")))?;
    app.restart();
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<UpdateInfo> {
    check_update(app).await
}

#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<bool> {
    install_update(app).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_store_install_path_is_detected() {
        assert!(is_store_path(Path::new(
            "C:/Program Files/WindowsApps/Noxglow_0.1.0.0_x64__abc/Noxglow.exe"
        )));
        assert!(is_store_path(Path::new(
            "C:/Program Files/windowsapps/App/app.exe"
        )));
    }

    #[test]
    fn a_regular_install_path_is_not_the_store() {
        assert!(!is_store_path(Path::new(
            "C:/Users/me/AppData/Local/Noxglow/Noxglow.exe"
        )));
        assert!(!is_store_path(Path::new(
            "C:/Games/WindowsAppsBackup/app.exe"
        )));
    }

    #[test]
    fn empty_endpoint_from_config_is_ignored() {
        assert_eq!(configured_from_config("{\"endpoint\":\"   \"}"), None);
    }

    #[test]
    fn corrupt_endpoint_config_is_ignored() {
        assert_eq!(configured_from_config("{not json"), None);
    }

    #[test]
    fn endpoint_from_config_is_trimmed() {
        assert_eq!(
            configured_from_config("{\"endpoint\":\" https://example.com/latest.json \"}"),
            Some("https://example.com/latest.json".into())
        );
    }

    #[test]
    fn endpoint_from_env_rejects_blank_values() {
        assert_eq!(configured_from_env(Some("  ".into())), None);
        assert_eq!(configured_from_env(None), None);
    }

    #[test]
    fn invalid_endpoint_is_a_typed_error() {
        let error = parse_endpoint("not a url").expect_err("invalid url should fail");
        assert_eq!(error.code(), "invalid-input");
    }

    #[test]
    fn https_endpoint_parses() {
        let url = parse_endpoint("https://example.com/latest.json").expect("valid url");
        assert_eq!(url.scheme(), "https");
    }
}
