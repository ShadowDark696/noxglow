use crate::contract::MemorySaver;
use crate::events;
use crate::state::AppState;
use crate::windows::{desktop, edge, wallpaper};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, WebviewWindow};

const PARK_AFTER: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(500);
const RETRY_WAKE: Duration = Duration::from_secs(2);

static PARKED: AtomicBool = AtomicBool::new(false);
static KICKED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Stay,
    Park(MemorySaver),
    Wake,
}

fn next_step(
    saver: MemorySaver,
    playing: bool,
    parked: Option<MemorySaver>,
    quiet: Duration,
) -> Step {
    let resting = saver != MemorySaver::Off && !playing && quiet >= PARK_AFTER;
    match parked {
        None if resting => Step::Park(saver),
        Some(_) if !resting => Step::Wake,
        Some(level) if level != saver => Step::Park(saver),
        _ => Step::Stay,
    }
}

pub fn is_parked() -> bool {
    PARKED.load(Ordering::Relaxed)
}

pub fn wake_now(app: &AppHandle) {
    KICKED.store(true, Ordering::Relaxed);
    PARKED.store(false, Ordering::Relaxed);
    wake_with_retry(app);
}

fn wake_with_retry(app: &AppHandle) {
    events::on_main(app, wake);
    let again = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(RETRY_WAKE).await;
        if !is_parked() {
            events::on_main(&again, wake);
        }
    });
}

fn saver_of(state: &AppState) -> MemorySaver {
    state
        .settings
        .read()
        .map(|settings| settings.performance.memory_saver)
        .unwrap_or_default()
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let mut quiet_since = Instant::now();
        let mut parked: Option<MemorySaver> = None;
        loop {
            tokio::time::sleep(POLL).await;
            let state = app.state::<Arc<AppState>>();
            let playing = state.is_playing();
            let kicked = KICKED.swap(false, Ordering::Relaxed);
            if kicked {
                parked = None;
                PARKED.store(false, Ordering::Relaxed);
                quiet_since = Instant::now();
            }
            if playing {
                quiet_since = Instant::now();
            }
            match next_step(saver_of(&state), playing, parked, quiet_since.elapsed()) {
                Step::Park(level) => {
                    parked = Some(level);
                    PARKED.store(true, Ordering::Relaxed);
                    events::on_main(&app, move |main| park(main, level));
                }
                Step::Wake => {
                    parked = None;
                    PARKED.store(false, Ordering::Relaxed);
                    wake_with_retry(&app);
                }
                Step::Stay => {
                    if kicked {
                        wake_with_retry(&app);
                    }
                }
            }
        }
    });
}

fn park(app: &AppHandle, level: MemorySaver) {
    let mut closed = 0;
    let keeps_wallpaper = wallpaper::stays_at_rest(app);
    for (label, window) in app.webview_windows() {
        let visual =
            (label == wallpaper::LABEL && !keeps_wallpaper) || label.starts_with(edge::PREFIX);
        let player = label == desktop::LABEL && level == MemorySaver::Max;
        if (visual || player) && window.destroy().is_ok() {
            closed += 1;
        }
    }
    if level != MemorySaver::Max {
        if let Err(error) = desktop::create(app) {
            tracing::warn!(%error, "player window could not come back");
        }
        if let Some(window) = app.get_webview_window(desktop::LABEL) {
            set_low_memory(&window, true);
        }
    }
    if let Some(window) = app.get_webview_window(wallpaper::LABEL) {
        set_low_memory(&window, true);
    }
    tracing::debug!(closed, ?level, "windows parked while nothing plays");
}

fn wake(app: &AppHandle) {
    if let Err(error) = desktop::create(app) {
        tracing::warn!(%error, "player window could not come back");
    }
    if let Some(window) = app.get_webview_window(desktop::LABEL) {
        set_low_memory(&window, false);
    }
    if let Some(window) = app.get_webview_window(wallpaper::LABEL) {
        set_low_memory(&window, false);
    }
    if let Err(error) = wallpaper::create(app) {
        tracing::warn!(%error, "wallpaper window could not come back");
    }
    if let Err(error) = edge::sync(app) {
        tracing::warn!(%error, "edge windows could not come back");
    }
    tracing::debug!("windows woke up for playback");
}

#[cfg(target_os = "windows")]
pub fn set_low_memory(window: &WebviewWindow, low: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows::core::Interface;

    let is_hidden = window.label() == desktop::LABEL && crate::windows::cover::is_covered();
    let level = if low || is_hidden {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    };
    let result = window.with_webview(move |webview| unsafe {
        let Ok(core) = webview.controller().CoreWebView2() else {
            return;
        };
        if let Ok(core) = core.cast::<ICoreWebView2_19>() {
            let _ = core.SetMemoryUsageTargetLevel(level);
        }
    });
    if let Err(error) = result {
        tracing::debug!(%error, "webview memory level could not be set");
    }
}

#[cfg(not(target_os = "windows"))]
pub fn set_low_memory(_window: &WebviewWindow, _low: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(600);

    #[test]
    fn silence_parks_only_after_the_grace_period() {
        let short = Duration::from_secs(10);
        assert_eq!(
            next_step(MemorySaver::Balanced, false, None, short),
            Step::Stay
        );
        assert_eq!(
            next_step(MemorySaver::Balanced, false, None, PARK_AFTER),
            Step::Park(MemorySaver::Balanced)
        );
    }

    #[test]
    fn off_never_parks_and_wakes_what_was_parked() {
        assert_eq!(next_step(MemorySaver::Off, false, None, LONG), Step::Stay);
        assert_eq!(
            next_step(MemorySaver::Off, false, Some(MemorySaver::Max), LONG),
            Step::Wake
        );
    }

    #[test]
    fn music_wakes_parked_windows() {
        assert_eq!(
            next_step(
                MemorySaver::Max,
                true,
                Some(MemorySaver::Max),
                Duration::ZERO
            ),
            Step::Wake
        );
    }

    #[test]
    fn a_new_level_while_resting_parks_again() {
        assert_eq!(
            next_step(MemorySaver::Max, false, Some(MemorySaver::Balanced), LONG),
            Step::Park(MemorySaver::Max)
        );
    }

    #[test]
    fn nothing_changes_while_already_in_place() {
        assert_eq!(
            next_step(MemorySaver::Balanced, true, None, Duration::ZERO),
            Step::Stay
        );
        assert_eq!(
            next_step(
                MemorySaver::Balanced,
                false,
                Some(MemorySaver::Balanced),
                LONG
            ),
            Step::Stay
        );
    }

    #[test]
    fn lowering_the_saver_while_resting_parks_at_the_softer_level() {
        assert_eq!(
            next_step(MemorySaver::Balanced, false, Some(MemorySaver::Max), LONG),
            Step::Park(MemorySaver::Balanced)
        );
    }

    #[test]
    fn turning_the_saver_off_while_resting_wakes_at_once() {
        assert_eq!(
            next_step(MemorySaver::Off, false, Some(MemorySaver::Balanced), LONG),
            Step::Wake
        );
        assert_eq!(
            next_step(
                MemorySaver::Off,
                false,
                Some(MemorySaver::Max),
                Duration::ZERO
            ),
            Step::Wake
        );
    }

    #[test]
    fn playing_wakes_windows_even_when_the_saver_gets_stricter() {
        assert_eq!(
            next_step(MemorySaver::Max, true, Some(MemorySaver::Balanced), LONG),
            Step::Wake
        );
    }
}
