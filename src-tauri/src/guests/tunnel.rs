use crate::contract::{GuestLink, GuestLinkState};
use crate::error::{AppError, Result};
use crate::events::{self, Event};
use crate::state::AppState;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::LazyLock;
use std::time::Duration;
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

const OPEN_TIMEOUT: Duration = Duration::from_secs(45);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(240);
const SMALLEST_BINARY: usize = 1_000_000;
const RELEASES: &str = "https://github.com/cloudflare/cloudflared/releases/latest/download";
const TUNNEL_DOMAIN: &str = ".trycloudflare.com";

static CHILD: LazyLock<tokio::sync::Mutex<Option<Child>>> =
    LazyLock::new(|| tokio::sync::Mutex::new(None));
static LINK: std::sync::Mutex<GuestLink> = std::sync::Mutex::new(GuestLink {
    state: GuestLinkState::Off,
    url: None,
    message: None,
});

fn link(state: GuestLinkState, url: Option<String>, message: Option<String>) -> GuestLink {
    GuestLink {
        state,
        url,
        message,
    }
}

pub fn status() -> GuestLink {
    LINK.lock()
        .map(|current| current.clone())
        .unwrap_or_else(|_| link(GuestLinkState::Off, None, None))
}

fn publish(app: &AppHandle, next: GuestLink) -> GuestLink {
    if let Ok(mut slot) = LINK.lock() {
        *slot = next.clone();
    }
    events::emit(app, Event::GuestLink(next.clone()));
    next
}

pub const MAX_ATTEMPTS: u32 = 6;

pub fn retry_delay(attempt: u32) -> Duration {
    let seconds = [2u64, 4, 8, 16, 30, 30];
    let base = seconds[(attempt as usize).min(seconds.len() - 1)];
    let jitter = (attempt as u64 * 137) % 1000;
    Duration::from_millis(base * 1000 + jitter)
}

pub async fn start(app: &AppHandle, state: &AppState) -> Result<GuestLink> {
    stop_child().await;
    super::close();
    publish(app, link(GuestLinkState::Starting, None, None));
    let mut last_error = None;
    let mut opened_host = None;
    for attempt in 0..MAX_ATTEMPTS {
        if attempt > 0 {
            let delay = retry_delay(attempt - 1);
            publish(
                app,
                link(
                    GuestLinkState::Starting,
                    None,
                    Some(format!("retrying in {} s", delay.as_secs())),
                ),
            );
            tokio::time::sleep(delay).await;
            if status().state == GuestLinkState::Off {
                return Err(AppError::Message("guest link cancelled".into()));
            }
        }
        match open(app, state).await {
            Ok(host) => {
                opened_host = Some(host);
                break;
            }
            Err(error) => {
                stop_child().await;
                super::close();
                last_error = Some(error);
                continue;
            }
        }
    }
    match opened_host {
        Some(host) => {
            let key = super::open_key();
            let url = format!("https://{host}/party?key={key}");
            tracing::info!("guest link ready");
            Ok(publish(app, link(GuestLinkState::Online, Some(url), None)))
        }
        None => {
            let error = last_error.unwrap_or_else(|| AppError::Message("guest link failed".into()));
            tracing::warn!(%error, "guest link failed");
            publish(
                app,
                link(GuestLinkState::Failed, None, Some(error.to_string())),
            );
            Err(error)
        }
    }
}

pub async fn stop(app: &AppHandle) -> GuestLink {
    stop_child().await;
    super::close();
    publish(app, link(GuestLinkState::Off, None, None))
}

pub fn shutdown() {
    if let Ok(mut slot) = CHILD.try_lock() {
        if let Some(child) = slot.as_mut() {
            let _ = child.start_kill();
        }
    }
}

async fn stop_child() {
    let taken = CHILD.lock().await.take();
    if let Some(mut child) = taken {
        let _ = child.kill().await;
    }
}

async fn open(app: &AppHandle, state: &AppState) -> Result<String> {
    let binary = binary(state).await?;
    let port = super::serve(app.clone()).await?;
    let mut command = Command::new(&binary);
    command
        .args(["tunnel", "--no-autoupdate", "--url"])
        .arg(format!("http://127.0.0.1:{port}"))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000);
    let mut child = command.spawn()?;
    let Some(output) = child.stderr.take() else {
        return Err(AppError::Message("cloudflared gave no output".into()));
    };
    *CHILD.lock().await = Some(child);
    let (found, wait) = tokio::sync::oneshot::channel::<String>();
    tokio::spawn(async move {
        let mut lines = BufReader::new(output).lines();
        let mut found = Some(found);
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(host) = tunnel_host(&line) {
                if let Some(sender) = found.take() {
                    let _ = sender.send(host);
                }
            }
        }
    });
    match tokio::time::timeout(OPEN_TIMEOUT, wait).await {
        Ok(Ok(host)) => Ok(host),
        Ok(Err(_)) => Err(AppError::Message(
            "cloudflared closed before the link was ready".into(),
        )),
        Err(_) => Err(AppError::Message("the link took too long to open".into())),
    }
}

fn tunnel_host(line: &str) -> Option<String> {
    line.split(|letter: char| letter.is_whitespace() || letter == '|')
        .filter_map(|word| word.strip_prefix("https://"))
        .map(|rest| rest.trim_end_matches('/'))
        .find(|host| is_tunnel_host(host))
        .map(String::from)
}

fn is_tunnel_host(host: &str) -> bool {
    let Some(name) = host.strip_suffix(TUNNEL_DOMAIN) else {
        return false;
    };
    !name.is_empty()
        && name != "api"
        && name.len() <= 63
        && !name.starts_with('-')
        && name
            .chars()
            .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-')
}

fn file_name() -> &'static str {
    if cfg!(windows) {
        "cloudflared.exe"
    } else {
        "cloudflared"
    }
}

fn asset() -> Option<&'static str> {
    if cfg!(windows) {
        Some("cloudflared-windows-amd64.exe")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("cloudflared-linux-amd64")
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        Some("cloudflared-linux-arm64")
    } else {
        None
    }
}

fn looks_runnable(bytes: &[u8]) -> bool {
    if cfg!(windows) {
        bytes.starts_with(b"MZ")
    } else {
        bytes.starts_with(b"\x7fELF")
    }
}

async fn binary(state: &AppState) -> Result<PathBuf> {
    let local = state.config_dir.join("bin").join(file_name());
    if local.is_file() {
        return Ok(local);
    }
    let Some(asset) = asset() else {
        return Err(AppError::NotConfigured(
            "install cloudflared to share a guest link".into(),
        ));
    };
    download(asset, &local).await?;
    Ok(local)
}

async fn download(asset: &str, target: &Path) -> Result<()> {
    let url = format!("{RELEASES}/{asset}");
    tracing::info!(%url, "downloading cloudflared");
    let client = reqwest::Client::builder()
        .timeout(DOWNLOAD_TIMEOUT)
        .https_only(true)
        .build()?;
    let bytes = client
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;
    if bytes.len() < SMALLEST_BINARY || !looks_runnable(&bytes) {
        return Err(AppError::Message(
            "cloudflared download was not a valid program".into(),
        ));
    }
    if let Some(parent) = target.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let partial = target.with_extension("part");
    tokio::fs::write(&partial, &bytes).await?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        tokio::fs::set_permissions(&partial, std::fs::Permissions::from_mode(0o755)).await?;
    }
    tokio::fs::rename(&partial, target).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_delays_grow_with_jitter() {
        assert!(retry_delay(0) >= Duration::from_secs(2));
        assert!(retry_delay(1) >= Duration::from_secs(4));
        assert!(retry_delay(2) >= Duration::from_secs(8));
        assert!(retry_delay(4) >= Duration::from_secs(30));
        assert!(retry_delay(10) <= Duration::from_secs(31));
    }

    #[test]
    fn the_link_is_read_from_the_banner() {
        let line = "2026-11-30T05:00:00Z INF |  https://quiet-river-sun.trycloudflare.com                 |";
        assert_eq!(
            tunnel_host(line),
            Some("quiet-river-sun.trycloudflare.com".into())
        );
    }

    #[test]
    fn other_hosts_are_ignored() {
        assert_eq!(
            tunnel_host("visit https://evil.com/trycloudflare.com"),
            None
        );
        assert_eq!(tunnel_host("https://a.b.trycloudflare.com"), None);
        assert_eq!(tunnel_host("https://UPPER.trycloudflare.com"), None);
        assert_eq!(tunnel_host("https://.trycloudflare.com"), None);
        assert_eq!(tunnel_host("https://api.trycloudflare.com.evil.io"), None);
        assert_eq!(tunnel_host("https://api.trycloudflare.com"), None);
    }
}
