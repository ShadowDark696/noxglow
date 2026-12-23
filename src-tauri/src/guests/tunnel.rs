use crate::contract::{GuestLink, GuestLinkState};
use crate::error::{AppError, Result};
use crate::events::{self, Event};
use crate::state::AppState;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::LazyLock;
use std::time::Duration;
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

const OPEN_TIMEOUT: Duration = Duration::from_secs(45);
const FIRST_LOOK: Duration = Duration::from_secs(6);
const LOOK_EVERY: Duration = Duration::from_secs(5);
const LOOK_FOR: Duration = Duration::from_secs(240);
const LOOK_TIMEOUT: Duration = Duration::from_secs(8);
const WAITING: &str = "waiting";
const UNVERIFIED: &str = "unverified";
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(240);
const SMALLEST_BINARY: usize = 1_000_000;
const RELEASES: &str = "https://github.com/cloudflare/cloudflared/releases/latest/download";
const TUNNEL_DOMAIN: &str = ".trycloudflare.com";

static CHILD: LazyLock<tokio::sync::Mutex<Option<Child>>> =
    LazyLock::new(|| tokio::sync::Mutex::new(None));
static ROUND: AtomicU64 = AtomicU64::new(0);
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

fn next_round() -> u64 {
    ROUND.fetch_add(1, Ordering::SeqCst) + 1
}

fn is_current(round: u64) -> bool {
    ROUND.load(Ordering::SeqCst) == round
}

fn cancelled_error() -> AppError {
    AppError::Message("guest link cancelled".into())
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

pub type LaunchFuture<'a> =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<String>> + Send + 'a>>;

pub async fn retrying<'a, L, P, C>(mut launch: L, mut report: P, cancelled: C) -> Result<String>
where
    L: FnMut() -> LaunchFuture<'a>,
    P: FnMut(GuestLink),
    C: Fn() -> bool,
{
    let mut last_error = None;
    for attempt in 0..MAX_ATTEMPTS {
        if attempt > 0 {
            if cancelled() {
                return Err(cancelled_error());
            }
            let delay = retry_delay(attempt - 1);
            report(link(
                GuestLinkState::Starting,
                None,
                Some(format!("retrying in {} s", delay.as_secs())),
            ));
            tokio::time::sleep(delay).await;
            if cancelled() {
                return Err(cancelled_error());
            }
        }
        match launch().await {
            Ok(host) => return Ok(host),
            Err(error) => {
                tracing::warn!(%error, "tunnel attempt failed");
                last_error = Some(error);
            }
        }
    }
    Err(last_error.unwrap_or_else(|| AppError::Message("guest link failed".into())))
}

pub type LookFuture<'a> = std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send + 'a>>;

pub async fn reachable<'a, L, C>(mut look: L, cancelled: C) -> bool
where
    L: FnMut() -> LookFuture<'a>,
    C: Fn() -> bool,
{
    let began = tokio::time::Instant::now();
    tokio::time::sleep(FIRST_LOOK).await;
    loop {
        if cancelled() {
            return false;
        }
        if look().await {
            return true;
        }
        if began.elapsed() >= LOOK_FOR {
            return false;
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
}

async fn answers(client: &reqwest::Client, url: &str) -> bool {
    client
        .get(url)
        .send()
        .await
        .is_ok_and(|reply| reply.status().is_success())
}

pub async fn start(app: &AppHandle, state: &AppState) -> Result<GuestLink> {
    let round = next_round();
    let is_stale = || !is_current(round);
    stop_child().await;
    super::close();
    publish(app, link(GuestLinkState::Starting, None, None));
    let launch = || -> LaunchFuture<'_> {
        Box::pin(async {
            let result = open(app, state, round).await;
            if result.is_err() && is_current(round) {
                stop_child().await;
                super::close();
            }
            result
        })
    };
    let opened = retrying(
        launch,
        |next| {
            publish(app, next);
        },
        is_stale,
    )
    .await;
    if is_stale() {
        return Ok(status());
    }
    match opened {
        Ok(host) => {
            let key = super::open_key();
            let url = format!("https://{host}/party?key={key}");
            publish(
                app,
                link(GuestLinkState::Starting, None, Some(WAITING.into())),
            );
            let began = tokio::time::Instant::now();
            let is_verified = match reqwest::Client::builder()
                .timeout(LOOK_TIMEOUT)
                .https_only(true)
                .build()
            {
                Ok(client) => reachable(|| Box::pin(answers(&client, &url)), is_stale).await,
                Err(_) => false,
            };
            if is_stale() {
                return Ok(status());
            }
            tracing::info!(
                is_verified,
                seconds = began.elapsed().as_secs(),
                "guest link ready"
            );
            let message = (!is_verified).then(|| UNVERIFIED.to_string());
            Ok(publish(
                app,
                link(GuestLinkState::Online, Some(url), message),
            ))
        }
        Err(error) => {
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
    next_round();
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

async fn open(app: &AppHandle, state: &AppState, round: u64) -> Result<String> {
    let binary = binary(state).await?;
    if !is_current(round) {
        return Err(cancelled_error());
    }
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
    let mut slot = CHILD.lock().await;
    if !is_current(round) {
        return Err(cancelled_error());
    }
    *slot = Some(child);
    drop(slot);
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

    #[tokio::test(start_paused = true)]
    async fn retries_until_the_banner_appears() {
        let attempts = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let counter = attempts.clone();
        let launch = move || {
            let counter = counter.clone();
            Box::pin(async move {
                let attempt = counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                match attempt {
                    0 => Err(AppError::Message("429 from cloudflare".into())),
                    1 => Err(AppError::Message(
                        "cloudflared closed before the link was ready".into(),
                    )),
                    _ => Ok("quiet-river-sun.trycloudflare.com".to_string()),
                }
            }) as LaunchFuture<'_>
        };
        let sink = log.clone();
        let host = retrying(
            launch,
            move |next| {
                if let Ok(mut slot) = sink.lock() {
                    slot.push(next);
                }
            },
            || false,
        )
        .await
        .expect("banner");
        assert_eq!(host, "quiet-river-sun.trycloudflare.com");
        assert_eq!(attempts.load(std::sync::atomic::Ordering::SeqCst), 3);
        let reports = log.lock().expect("log");
        assert_eq!(reports.len(), 2);
        assert!(reports
            .iter()
            .all(|report| report.state == GuestLinkState::Starting));
        assert!(reports[0]
            .message
            .as_deref()
            .unwrap_or_default()
            .starts_with("retrying in 2 s"));
        assert!(reports[1]
            .message
            .as_deref()
            .unwrap_or_default()
            .starts_with("retrying in 4 s"));
    }

    #[tokio::test(start_paused = true)]
    async fn stopping_the_link_cancels_the_backoff() {
        let attempts = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let cancelled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let counter = attempts.clone();
        let launch = move || {
            let counter = counter.clone();
            Box::pin(async move {
                counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Err::<String, AppError>(AppError::Message("429 from cloudflare".into()))
            }) as LaunchFuture<'_>
        };
        let stop = cancelled.clone();
        let result = retrying(
            launch,
            move |_| stop.store(true, std::sync::atomic::Ordering::SeqCst),
            move || cancelled.load(std::sync::atomic::Ordering::SeqCst),
        )
        .await;
        assert!(result.is_err());
        assert_eq!(attempts.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn the_last_error_is_kept_after_six_attempts() {
        let attempts = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = attempts.clone();
        let launch = move || {
            let counter = counter.clone();
            Box::pin(async move {
                counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Err::<String, AppError>(AppError::Message("429 from cloudflare".into()))
            }) as LaunchFuture<'_>
        };
        let error = retrying(launch, |_| {}, || false)
            .await
            .expect_err("no banner");
        assert!(error.to_string().contains("429"));
        assert_eq!(
            attempts.load(std::sync::atomic::Ordering::SeqCst),
            MAX_ATTEMPTS as usize
        );
    }

    fn looks(
        ready_at: usize,
    ) -> (
        std::sync::Arc<std::sync::atomic::AtomicUsize>,
        impl FnMut() -> LookFuture<'static>,
    ) {
        let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = count.clone();
        let look = move || {
            let seen = counter.fetch_add(1, Ordering::SeqCst) + 1;
            Box::pin(async move { seen >= ready_at }) as LookFuture<'static>
        };
        (count, look)
    }

    #[tokio::test(start_paused = true)]
    async fn the_link_waits_until_the_address_answers() {
        let (count, look) = looks(4);
        let began = tokio::time::Instant::now();
        assert!(reachable(look, || false).await);
        assert_eq!(count.load(Ordering::SeqCst), 4);
        assert_eq!(began.elapsed(), FIRST_LOOK + LOOK_EVERY * 3);
    }

    #[tokio::test(start_paused = true)]
    async fn a_silent_address_gives_up_after_the_limit() {
        let (_, look) = looks(usize::MAX);
        let began = tokio::time::Instant::now();
        assert!(!reachable(look, || false).await);
        assert!(began.elapsed() >= LOOK_FOR);
        assert!(began.elapsed() <= LOOK_FOR + LOOK_EVERY);
    }

    #[tokio::test(start_paused = true)]
    async fn cancelling_stops_the_looks() {
        let (count, look) = looks(usize::MAX);
        let watched = count.clone();
        assert!(!reachable(look, move || watched.load(Ordering::SeqCst) >= 2).await);
        assert_eq!(count.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn retry_delays_grow_with_jitter() {
        assert!(retry_delay(0) >= Duration::from_secs(2));
        assert!(retry_delay(1) >= Duration::from_secs(4));
        assert!(retry_delay(2) >= Duration::from_secs(8));
        assert!(retry_delay(4) >= Duration::from_secs(30));
        assert!(retry_delay(10) <= Duration::from_secs(31));
    }

    #[test]
    fn tunnel_names_must_be_short_lowercase_labels() {
        assert!(is_tunnel_host("a.trycloudflare.com"));
        assert!(is_tunnel_host("dry-dawn-1234.trycloudflare.com"));
        assert!(!is_tunnel_host("Dry-Dawn.trycloudflare.com"));
        assert!(!is_tunnel_host("-dawn.trycloudflare.com"));
        assert!(!is_tunnel_host("dry.dawn.trycloudflare.com"));
        assert!(!is_tunnel_host("dry dawn.trycloudflare.com"));
        assert!(is_tunnel_host("api2.trycloudflare.com"));
    }

    #[test]
    fn very_long_tunnel_names_are_rejected() {
        let longest = format!("{}.trycloudflare.com", "a".repeat(63));
        let longer = format!("{}.trycloudflare.com", "a".repeat(64));
        assert!(is_tunnel_host(&longest));
        assert!(!is_tunnel_host(&longer));
    }

    #[test]
    fn the_first_real_link_in_the_log_wins() {
        let line = "INF | https://one.trycloudflare.com/ https://two.trycloudflare.com";
        assert_eq!(tunnel_host(line), Some("one.trycloudflare.com".into()));
    }

    #[test]
    fn a_plain_http_link_is_not_secure_enough() {
        assert_eq!(tunnel_host("http://one.trycloudflare.com"), None);
    }

    #[test]
    fn a_trailing_slash_is_trimmed() {
        assert_eq!(
            tunnel_host("https://one.trycloudflare.com/"),
            Some("one.trycloudflare.com".into())
        );
    }

    #[test]
    fn only_native_programs_are_accepted() {
        if cfg!(windows) {
            assert!(looks_runnable(b"MZ\x90\x00"));
            assert!(!looks_runnable(b"\x7fELF"));
        } else {
            assert!(looks_runnable(b"\x7fELF"));
            assert!(!looks_runnable(b"MZ"));
        }
        assert!(!looks_runnable(b""));
        assert!(!looks_runnable(b"<html>"));
    }

    #[test]
    fn the_binary_has_a_platform_name() {
        let expected = if cfg!(windows) {
            "cloudflared.exe"
        } else {
            "cloudflared"
        };
        assert_eq!(file_name(), expected);
    }

    #[test]
    fn attempts_are_bounded_and_back_off() {
        assert_eq!(MAX_ATTEMPTS, 6);
        assert!(retry_delay(0) < retry_delay(1));
        assert!(retry_delay(1) < retry_delay(2));
        assert_eq!(retry_delay(5).as_secs(), 30);
        assert_eq!(retry_delay(99).as_secs(), 30);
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
