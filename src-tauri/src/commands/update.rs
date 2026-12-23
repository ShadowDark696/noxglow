use crate::contract::UpdateInfo;
use crate::error::{AppError, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, Updater, UpdaterExt};
use url::Url;

const ENV_ENDPOINT: &str = "NOXGLOW_UPDATE_ENDPOINT";
const ENV_TOKEN: &str = "NOXGLOW_UPDATE_TOKEN";
const ENV_API: &str = "NOXGLOW_UPDATE_API";
const CONFIG_FILE: &str = "updater.json";
const DEFAULT_REPO: &str = "ShadowDark696/noxglow";
const DEFAULT_API: &str = "https://api.github.com";
const GITHUB_ACCEPT: &str = "application/vnd.github+json";
const GITHUB_VERSION: &str = "2022-11-28";

#[derive(Debug, Default, Deserialize)]
struct UpdaterConfig {
    #[serde(default)]
    endpoint: String,
    #[serde(default)]
    token: String,
    #[serde(default)]
    repository: String,
}

#[derive(Debug, Clone, Deserialize)]
struct GitHubAsset {
    name: String,
    url: String,
}

#[derive(Debug, Clone, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

fn configured_from_env(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn parse_config(raw: &str) -> UpdaterConfig {
    serde_json::from_str(raw).unwrap_or_default()
}

fn endpoint_file(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join(CONFIG_FILE))
}

fn read_config(app: &AppHandle) -> UpdaterConfig {
    endpoint_file(app)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|raw| parse_config(&raw))
        .unwrap_or_default()
}

fn configured_endpoint(config: &UpdaterConfig) -> Option<String> {
    configured_from_env(std::env::var(ENV_ENDPOINT).ok()).or_else(|| {
        let value = config.endpoint.trim().to_string();
        (!value.is_empty()).then_some(value)
    })
}

fn configured_token(config: &UpdaterConfig) -> Option<String> {
    [
        std::env::var(ENV_TOKEN).ok(),
        Some(config.token.clone()),
        std::env::var("GH_TOKEN").ok(),
        std::env::var("GITHUB_TOKEN").ok(),
    ]
    .into_iter()
    .flatten()
    .map(|value| value.trim().to_string())
    .find(|value| !value.is_empty())
}

fn configured_repo(config: &UpdaterConfig) -> String {
    let value = config.repository.trim();
    if value.is_empty() {
        DEFAULT_REPO.to_string()
    } else {
        value.to_string()
    }
}

fn github_api() -> String {
    configured_from_env(std::env::var(ENV_API).ok())
        .map(|value| value.trim_end_matches('/').to_string())
        .unwrap_or_else(|| DEFAULT_API.to_string())
}

fn target_key() -> Option<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("windows-x86_64")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("darwin-aarch64")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("linux-x86_64")
    } else {
        None
    }
}

fn installer_suffix() -> Option<&'static str> {
    if cfg!(target_os = "windows") {
        Some("-setup.exe")
    } else if cfg!(target_os = "macos") {
        Some(".app.tar.gz")
    } else if cfg!(target_os = "linux") {
        Some(".AppImage")
    } else {
        None
    }
}

fn select_installer<'a>(
    release: &'a GitHubRelease,
    suffix: &str,
) -> Option<(&'a GitHubAsset, &'a GitHubAsset)> {
    let setup = release
        .assets
        .iter()
        .find(|asset| asset.name.ends_with(suffix) && !asset.name.ends_with(".sig"))?;
    let signature_name = format!("{}.sig", setup.name);
    let signature = release
        .assets
        .iter()
        .find(|asset| asset.name == signature_name)?;
    Some((setup, signature))
}

fn private_manifest(
    release: &GitHubRelease,
    installer_url: &str,
    signature: &str,
    target: &str,
) -> serde_json::Value {
    let version = release.tag_name.trim().trim_start_matches('v');
    let mut platforms = serde_json::Map::new();
    platforms.insert(
        target.to_string(),
        serde_json::json!({
            "signature": signature.trim(),
            "url": installer_url,
        }),
    );
    serde_json::json!({
        "version": version,
        "notes": release.body.trim(),
        "pub_date": release.published_at,
        "platforms": platforms,
    })
}

fn parse_endpoint(raw: &str) -> Result<Url> {
    Url::parse(raw)
        .map_err(|error| AppError::InvalidInput(format!("invalid update endpoint: {error}")))
}

fn build_updater(app: &AppHandle, endpoint: Option<&str>, token: Option<&str>) -> Result<Updater> {
    let mut builder = app.updater_builder();
    if let Some(raw) = endpoint {
        builder = builder
            .endpoints(vec![parse_endpoint(raw)?])
            .map_err(|error| AppError::Message(format!("invalid update endpoint: {error}")))?;
    }
    if let Some(token) = token {
        builder = builder
            .header("Authorization", format!("Bearer {token}"))
            .map_err(|error| AppError::Message(format!("invalid update token: {error}")))?;
    }
    builder
        .build()
        .map_err(|error| AppError::Message(format!("updater unavailable: {error}")))
}

async fn fetch_release(
    client: &reqwest::Client,
    api: &str,
    repo: &str,
    token: &str,
) -> Result<GitHubRelease> {
    let response = client
        .get(format!("{api}/repos/{repo}/releases/latest"))
        .header("Authorization", format!("Bearer {token}"))
        .header("Accept", GITHUB_ACCEPT)
        .header("X-GitHub-Api-Version", GITHUB_VERSION)
        .send()
        .await
        .map_err(|error| AppError::Message(format!("update check failed: {error}")))?;
    if !response.status().is_success() {
        return Err(AppError::Message(format!(
            "update check failed: GitHub release request returned {}",
            response.status()
        )));
    }
    response
        .json()
        .await
        .map_err(|error| AppError::Message(format!("update check failed: {error}")))
}

async fn fetch_signature(client: &reqwest::Client, url: &str, token: &str) -> Result<String> {
    let response = client
        .get(url)
        .header("Authorization", format!("Bearer {token}"))
        .header("Accept", "application/octet-stream")
        .header("X-GitHub-Api-Version", GITHUB_VERSION)
        .send()
        .await
        .map_err(|error| AppError::Message(format!("update check failed: {error}")))?;
    if !response.status().is_success() {
        return Err(AppError::Message(format!(
            "update check failed: signature request returned {}",
            response.status()
        )));
    }
    response
        .text()
        .await
        .map_err(|error| AppError::Message(format!("update check failed: {error}")))
}

async fn github_update(
    app: &AppHandle,
    config: &UpdaterConfig,
    token: &str,
) -> Result<Option<Update>> {
    let target = target_key().ok_or_else(|| {
        AppError::Message("update check failed: unsupported platform".to_string())
    })?;
    let suffix = installer_suffix().ok_or_else(|| {
        AppError::Message("update check failed: unsupported platform".to_string())
    })?;
    let client = reqwest::Client::builder()
        .user_agent(format!("Noxglow/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|error| AppError::Message(format!("update check failed: {error}")))?;
    let release = fetch_release(&client, &github_api(), &configured_repo(config), token).await?;
    let (setup, signature_asset) = select_installer(&release, suffix).ok_or_else(|| {
        AppError::Message(format!(
            "update check failed: release {} has no installer for {target}",
            release.tag_name
        ))
    })?;
    let signature = fetch_signature(&client, &signature_asset.url, token).await?;
    let manifest = private_manifest(&release, &setup.url, &signature, target);
    let updater = build_updater(app, None, Some(token))?;
    updater
        .restore_update(manifest)
        .map_err(|error| AppError::Message(format!("update check failed: {error}")))
}

pub(crate) async fn find_update(app: &AppHandle) -> Result<Option<Update>> {
    let config = read_config(app);
    if let Some(endpoint) = configured_endpoint(&config) {
        let updater = build_updater(app, Some(&endpoint), None)?;
        return updater
            .check()
            .await
            .map_err(|error| AppError::Message(format!("update check failed: {error}")));
    }
    if let Some(token) = configured_token(&config) {
        match github_update(app, &config, &token).await {
            Ok(update) => return Ok(update),
            Err(error) => tracing::info!(%error, "falling back to the public update list"),
        }
    }
    let updater = build_updater(app, None, None)?;
    updater
        .check()
        .await
        .map_err(|error| AppError::Message(format!("update check failed: {error}")))
}

fn is_store_path(path: &Path) -> bool {
    path.components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case("WindowsApps"))
}

pub(crate) fn store_managed() -> bool {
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
    let Some(update) = find_update(&app).await? else {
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
    let Some(update) = find_update(&app).await? else {
        return Ok(false);
    };
    tracing::info!(version = %update.version, "installing signed update");
    crate::queue_store::flush(&app);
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

    fn asset(name: &str, url: &str) -> GitHubAsset {
        GitHubAsset {
            name: name.into(),
            url: url.into(),
        }
    }

    fn release() -> GitHubRelease {
        GitHubRelease {
            tag_name: "v0.1.5".into(),
            body: "  notes  ".into(),
            published_at: Some("2026-12-22T03:00:00Z".into()),
            assets: vec![
                asset("Noxglow_0.1.5_x64-installer.exe", "installer"),
                asset("Noxglow_0.1.5_x64-setup.exe", "setup"),
                asset("Noxglow_0.1.5_x64-setup.exe.sig", "signature"),
            ],
        }
    }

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
        assert_eq!(parse_config("{\"endpoint\":\"   \"}").endpoint.trim(), "");
    }

    #[test]
    fn corrupt_endpoint_config_is_ignored() {
        assert_eq!(parse_config("{not json").endpoint, "");
    }

    #[test]
    fn endpoint_from_config_is_trimmed() {
        let config = parse_config("{\"endpoint\":\" https://example.com/latest.json \"}");
        assert_eq!(config.endpoint.trim(), "https://example.com/latest.json");
    }

    #[test]
    fn token_from_config_is_trimmed() {
        let config = parse_config("{\"token\":\"  gho_test  \"}");
        assert_eq!(config.token.trim(), "gho_test");
    }

    #[test]
    fn blank_or_corrupt_token_config_is_ignored() {
        assert_eq!(parse_config("{\"token\":\"   \"}").token.trim(), "");
        assert_eq!(parse_config("{not json").token, "");
    }

    #[test]
    fn endpoint_from_env_rejects_blank_values() {
        assert_eq!(configured_from_env(Some("  ".into())), None);
        assert_eq!(configured_from_env(None), None);
    }

    #[test]
    fn the_repository_defaults_to_noxglow() {
        assert_eq!(configured_repo(&UpdaterConfig::default()), DEFAULT_REPO);
        assert_eq!(
            configured_repo(&parse_config("{\"repository\":\" owner/repo \"}")),
            "owner/repo"
        );
    }

    #[test]
    fn the_installer_and_signature_assets_are_selected_by_name() {
        let release = release();
        let (setup, signature) = select_installer(&release, "-setup.exe").expect("assets");
        assert_eq!(setup.url, "setup");
        assert_eq!(signature.url, "signature");
        assert!(select_installer(&release, ".AppImage").is_none());
    }

    #[test]
    fn the_private_manifest_uses_the_target_and_signature() {
        let manifest = private_manifest(
            &release(),
            "https://api.github.com/repos/ShadowDark696/noxglow/releases/assets/2",
            "  signature  ",
            "windows-x86_64",
        );
        assert_eq!(manifest["version"], "0.1.5");
        assert_eq!(manifest["notes"], "notes");
        assert_eq!(
            manifest["platforms"]["windows-x86_64"]["signature"],
            "signature"
        );
        assert_eq!(
            manifest["platforms"]["windows-x86_64"]["url"],
            "https://api.github.com/repos/ShadowDark696/noxglow/releases/assets/2"
        );
    }

    #[test]
    fn the_platform_target_is_known() {
        assert!(target_key().is_some());
        assert!(installer_suffix().is_some());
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
