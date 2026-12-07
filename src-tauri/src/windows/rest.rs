use crate::events;
use crate::state::AppState;
use crate::windows::{edge, wallpaper};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

const PARK_AFTER: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(500);

static PARKED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Stay,
    Park,
    Wake,
}

fn next_step(playing: bool, parked: bool, quiet: Duration) -> Step {
    match (playing, parked) {
        (true, true) => Step::Wake,
        (false, false) if quiet >= PARK_AFTER => Step::Park,
        _ => Step::Stay,
    }
}

pub fn is_parked() -> bool {
    PARKED.load(Ordering::Relaxed)
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let mut quiet_since = Instant::now();
        loop {
            tokio::time::sleep(POLL).await;
            let playing = app.state::<Arc<AppState>>().is_playing();
            if playing {
                quiet_since = Instant::now();
            }
            match next_step(playing, is_parked(), quiet_since.elapsed()) {
                Step::Park => {
                    PARKED.store(true, Ordering::Relaxed);
                    events::on_main(&app, park);
                }
                Step::Wake => {
                    PARKED.store(false, Ordering::Relaxed);
                    events::on_main(&app, wake);
                }
                Step::Stay => {}
            }
        }
    });
}

fn park(app: &AppHandle) {
    let mut closed = 0;
    for (label, window) in app.webview_windows() {
        let visual = label == wallpaper::LABEL || label.starts_with(edge::PREFIX);
        if visual && window.destroy().is_ok() {
            closed += 1;
        }
    }
    tracing::debug!(closed, "visual windows parked while nothing plays");
}

fn wake(app: &AppHandle) {
    if let Err(error) = wallpaper::create(app) {
        tracing::warn!(%error, "wallpaper window could not come back");
    }
    if let Err(error) = edge::sync(app) {
        tracing::warn!(%error, "edge windows could not come back");
    }
    tracing::debug!("visual windows woke up for playback");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_parks_only_after_the_grace_period() {
        assert_eq!(next_step(false, false, Duration::from_secs(10)), Step::Stay);
        assert_eq!(next_step(false, false, PARK_AFTER), Step::Park);
    }

    #[test]
    fn music_wakes_parked_windows() {
        assert_eq!(next_step(true, true, Duration::ZERO), Step::Wake);
    }

    #[test]
    fn nothing_changes_while_already_in_place() {
        assert_eq!(next_step(true, false, Duration::ZERO), Step::Stay);
        assert_eq!(next_step(false, true, PARK_AFTER * 10), Step::Stay);
    }
}
