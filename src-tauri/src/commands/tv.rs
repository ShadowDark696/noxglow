use crate::contract::{TvCastStatus, TvDevice};
use crate::error::{AppError, Result};
use crate::state::AppState;
use std::net::Ipv4Addr;
use std::sync::Arc;
use tauri::{AppHandle, Manager};

fn checked_host(host: &str) -> Result<String> {
    host.parse::<Ipv4Addr>()
        .map(|address| address.to_string())
        .map_err(|_| AppError::InvalidInput("the TV address is not an IPv4 address".into()))
}

#[tauri::command]
pub async fn tv_scan() -> Result<Vec<TvDevice>> {
    tokio::task::spawn_blocking(crate::tv::scan)
        .await
        .map_err(|error| AppError::Message(error.to_string()))
}

#[tauri::command]
pub async fn tv_cast(app: AppHandle, host: String) -> Result<TvCastStatus> {
    let host = checked_host(&host)?;
    let url = crate::remote::tv_url(&app);
    let cache = app.path().app_cache_dir()?;
    let target = host.clone();
    let status = tokio::task::spawn_blocking(move || crate::tv::cast(&target, &url, &cache))
        .await
        .map_err(|error| AppError::Message(error.to_string()))?;
    if status == TvCastStatus::Playing {
        if let Err(error) = remember(&app, Some(host.as_str())) {
            tracing::warn!(%error, "tv host could not be saved");
        }
    }
    Ok(status)
}

fn remember(app: &AppHandle, host: Option<&str>) -> Result<()> {
    let state = app.state::<Arc<AppState>>().inner().clone();
    let mut current = state.settings();
    let wanted = host.map(str::to_string);
    if current.tv_host == wanted {
        return Ok(());
    }
    current.tv_host = wanted;
    crate::settings::save(&state.config_dir, &current)?;
    if let Ok(mut slot) = state.settings.write() {
        *slot = current.clone();
    }
    crate::events::emit(app, crate::events::Event::Settings(Box::new(current)));
    Ok(())
}

#[tauri::command]
pub async fn tv_stop(app: AppHandle, host: String) -> Result<()> {
    let host = checked_host(&host)?;
    if let Err(error) = remember(&app, None) {
        tracing::warn!(%error, "tv host could not be cleared");
    }
    tokio::task::spawn_blocking(move || crate::tv::stop(&host))
        .await
        .map_err(|error| AppError::Message(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_addresses_pass() {
        assert_eq!(
            checked_host("192.168.1.21").ok().as_deref(),
            Some("192.168.1.21")
        );
    }

    #[test]
    fn shell_tricks_are_rejected() {
        assert!(checked_host("1.2.3.4; reboot").is_err());
    }
}
