use crate::contract::{TvCastStatus, TvDevice};
use crate::error::{AppError, Result};
use std::net::Ipv4Addr;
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
    tokio::task::spawn_blocking(move || crate::tv::cast(&host, &url, &cache))
        .await
        .map_err(|error| AppError::Message(error.to_string()))
}

#[tauri::command]
pub async fn tv_stop(host: String) -> Result<()> {
    let host = checked_host(&host)?;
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
