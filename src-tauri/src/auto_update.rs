use crate::commands::update::{find_update, store_managed};
use crate::contract::GuestLinkState;
use crate::error::{AppError, Result};
use crate::state::{now_ms, AppState};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::Update;

const SETTLE: Duration = Duration::from_secs(10);
const RETRY: Duration = Duration::from_secs(60);
const QUIET_POLL: Duration = Duration::from_secs(20);
const CHECKS: u32 = 5;
const COOLDOWN_MS: i64 = 24 * 60 * 60 * 1000;
const ATTEMPT_FILE: &str = "update-attempt.json";
const UNINSTALLER: &str = "uninstall.exe";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Attempt {
    version: String,
    at: i64,
}

pub fn spawn(app: AppHandle) {
    if cfg!(debug_assertions) || store_managed() || !replaceable() {
        return;
    }
    tokio::spawn(async move { run(&app).await });
}

fn replaceable() -> bool {
    let has_uninstaller = std::env::current_exe().is_ok_and(|exe| beside_uninstaller(&exe));
    let is_appimage = std::env::var_os("APPIMAGE").is_some();
    (cfg!(windows) && has_uninstaller) || (cfg!(target_os = "linux") && is_appimage)
}

fn beside_uninstaller(exe: &Path) -> bool {
    exe.with_file_name(UNINSTALLER).is_file()
}

async fn run(app: &AppHandle) {
    let Some(state) = app
        .try_state::<Arc<AppState>>()
        .map(|state| state.inner().clone())
    else {
        return;
    };
    tokio::time::sleep(SETTLE).await;
    for check in 0..CHECKS {
        if check > 0 {
            tokio::time::sleep(RETRY).await;
        }
        if !is_wanted(&state) {
            return;
        }
        match fetch(app, &state).await {
            Ok(Some((update, bytes))) => {
                if let Err(error) = install(app, &state, &update, &bytes).await {
                    tracing::warn!(%error, "automatic update could not be installed");
                }
                return;
            }
            Ok(None) => return,
            Err(error) => tracing::info!(%error, check, "automatic update is not reachable"),
        }
    }
}

fn is_wanted(state: &AppState) -> bool {
    state.settings().updates.automatic
}

async fn fetch(app: &AppHandle, state: &AppState) -> Result<Option<(Update, Vec<u8>)>> {
    let Some(update) = find_update(app).await? else {
        return Ok(None);
    };
    let previous = read_attempt(&attempt_path(state));
    if !may_try(previous.as_ref(), &update.version, now_ms()) {
        tracing::info!(version = %update.version, "automatic update was already tried today");
        return Ok(None);
    }
    tracing::info!(version = %update.version, "downloading update");
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|error| AppError::Message(format!("update download failed: {error}")))?;
    Ok(Some((update, bytes)))
}

async fn install(app: &AppHandle, state: &AppState, update: &Update, bytes: &[u8]) -> Result<()> {
    while is_busy(state) {
        tokio::time::sleep(QUIET_POLL).await;
    }
    if !is_wanted(state) {
        return Ok(());
    }
    write_attempt(
        &attempt_path(state),
        &Attempt {
            version: update.version.clone(),
            at: now_ms(),
        },
    )?;
    crate::queue_store::flush(app);
    tracing::info!(version = %update.version, "installing update");
    update
        .install(bytes)
        .map_err(|error| AppError::Message(format!("update install failed: {error}")))?;
    app.restart();
}

fn is_busy(state: &AppState) -> bool {
    state.is_playing()
        || matches!(
            crate::guests::tunnel::status().state,
            GuestLinkState::Starting | GuestLinkState::Online
        )
}

fn may_try(previous: Option<&Attempt>, version: &str, now: i64) -> bool {
    previous.is_none_or(|attempt| {
        attempt.version != version || !(0..COOLDOWN_MS).contains(&(now - attempt.at))
    })
}

fn attempt_path(state: &AppState) -> PathBuf {
    state.config_dir.join(ATTEMPT_FILE)
}

fn read_attempt(path: &Path) -> Option<Attempt> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_attempt(path: &Path, attempt: &Attempt) -> Result<()> {
    std::fs::write(path, serde_json::to_string(attempt)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000_000;

    fn attempt(version: &str, at: i64) -> Attempt {
        Attempt {
            version: version.into(),
            at,
        }
    }

    fn folder(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("noxglow-auto-update-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).expect("folder");
        path
    }

    #[test]
    fn a_first_update_is_tried() {
        assert!(may_try(None, "0.1.11", NOW));
    }

    #[test]
    fn a_failed_version_waits_a_day() {
        let previous = attempt("0.1.11", NOW);
        assert!(!may_try(Some(&previous), "0.1.11", NOW + 60_000));
        assert!(!may_try(Some(&previous), "0.1.11", NOW + COOLDOWN_MS - 1));
        assert!(may_try(Some(&previous), "0.1.11", NOW + COOLDOWN_MS));
    }

    #[test]
    fn a_newer_version_does_not_wait() {
        let previous = attempt("0.1.11", NOW);
        assert!(may_try(Some(&previous), "0.1.12", NOW + 1));
    }

    #[test]
    fn a_clock_that_went_back_does_not_block_updates() {
        let previous = attempt("0.1.11", NOW);
        assert!(may_try(Some(&previous), "0.1.11", NOW - 60_000));
    }

    #[test]
    fn the_attempt_survives_a_restart() {
        let folder = folder("attempt");
        let path = folder.join(ATTEMPT_FILE);
        assert_eq!(read_attempt(&path), None);
        write_attempt(&path, &attempt("0.1.11", NOW)).expect("write");
        assert_eq!(read_attempt(&path), Some(attempt("0.1.11", NOW)));
        std::fs::write(&path, "{broken").expect("break");
        assert_eq!(read_attempt(&path), None);
        std::fs::remove_dir_all(folder).ok();
    }

    #[test]
    fn a_loose_exe_is_not_replaceable() {
        let folder = folder("loose");
        let exe = folder.join("noxglow.exe");
        assert!(!beside_uninstaller(&exe));
        std::fs::write(folder.join(UNINSTALLER), "x").expect("uninstaller");
        assert!(beside_uninstaller(&exe));
        std::fs::remove_dir_all(folder).ok();
    }
}
