use crate::contract::UpdateInfo;
use crate::error::{AppError, Result};
use crate::state::AppState;
use serde::Deserialize;
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_updater::UpdaterExt;

const LATEST: &str = "https://api.github.com/repos/ShadowDark696/noxglow/releases/latest";

#[derive(Debug, Deserialize)]
struct Release {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: Option<String>,
}

#[tauri::command]
pub async fn update_check(state: State<'_, Arc<AppState>>) -> Result<UpdateInfo> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let response = state
        .http
        .get(LATEST)
        .header("accept", "application/vnd.github+json")
        .send()
        .await?;
    if !response.status().is_success() {
        tracing::debug!(status = %response.status(), "no published release to compare");
        return Ok(UpdateInfo {
            latest: current.clone(),
            available: false,
            notes: None,
            url: None,
            current,
        });
    }
    let release: Release = response.json().await?;
    let latest = release.tag_name.trim_start_matches('v').to_string();
    let available = newer(&latest, &current);
    let notes = release
        .body
        .map(|body| body.trim().to_string())
        .filter(|body| !body.is_empty());
    Ok(UpdateInfo {
        current,
        latest,
        available,
        notes,
        url: release.html_url,
    })
}

fn parts(version: &str) -> Vec<u64> {
    version
        .trim_start_matches('v')
        .split(['.', '-', '+'])
        .filter_map(|part| part.parse::<u64>().ok())
        .collect()
}

fn newer(latest: &str, current: &str) -> bool {
    let latest = parts(latest);
    let current = parts(current);
    if latest.is_empty() || current.is_empty() {
        return false;
    }
    for index in 0..latest.len().max(current.len()) {
        let left = latest.get(index).copied().unwrap_or_default();
        let right = current.get(index).copied().unwrap_or_default();
        if left != right {
            return left > right;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_without_padding() {
        assert!(newer("0.2.0", "0.1.0"));
        assert!(newer("v0.1.1", "0.1"));
        assert!(!newer("0.1.0", "0.1.0"));
        assert!(!newer("0.1", "0.1.0"));
        assert!(!newer("garbage", "0.1.0"));
    }
}

#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<bool> {
    let updater = app
        .updater()
        .map_err(|error| AppError::Message(error.to_string()))?;
    let Some(update) = updater
        .check()
        .await
        .map_err(|error| AppError::Message(error.to_string()))?
    else {
        return Ok(false);
    };
    tracing::info!(version = %update.version, "installing update");
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|error| AppError::Message(error.to_string()))?;
    app.restart();
}
