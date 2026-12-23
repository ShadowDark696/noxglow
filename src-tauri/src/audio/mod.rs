pub mod analyzer;
#[cfg(target_os = "windows")]
pub mod app_tap;
pub mod capture;
pub mod crossfade;
pub mod effects;
pub mod eq;
mod fft;
pub mod loudness;
pub mod offline;
pub(crate) mod retry;

use crate::contract::BeatFrame;
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager};

const BEAT_EVERY: Duration = Duration::from_millis(33);

pub(crate) fn keep_onset(waiting: BeatFrame, next: BeatFrame) -> BeatFrame {
    BeatFrame {
        onset: waiting.onset || next.onset,
        ..next
    }
}

fn take_beat(latest: &Mutex<BeatFrame>) -> BeatFrame {
    let Ok(mut slot) = latest.lock() else {
        return BeatFrame::default();
    };
    let frame = *slot;
    slot.onset = false;
    frame
}

pub fn spawn(app: AppHandle) {
    let latest = Arc::new(Mutex::new(BeatFrame::default()));
    let paused = Arc::new(AtomicBool::new(true));
    if let Err(error) = capture::start(latest.clone(), paused.clone()) {
        tracing::warn!(%error, "beat capture unavailable");
    }
    tokio::spawn(async move {
        loop {
            let state = app.state::<Arc<AppState>>();
            let playing = state.is_playing();
            paused.store(!playing, Ordering::Relaxed);
            tokio::time::sleep(if playing {
                BEAT_EVERY
            } else {
                Duration::from_millis(500)
            })
            .await;
            if !playing {
                continue;
            }
            let frame = take_beat(&latest);
            if let Ok(mut slot) = state.last_beat.lock() {
                *slot = frame;
            }
            events::emit(&app, Event::Beat(frame));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hit_between_two_sends_is_not_lost() {
        let hit = BeatFrame {
            onset: true,
            ..BeatFrame::default()
        };
        let calm = BeatFrame {
            bass: 0.4,
            ..BeatFrame::default()
        };
        let latest = Mutex::new(keep_onset(hit, calm));
        let sent = take_beat(&latest);
        assert!(sent.onset);
        assert_eq!(sent.bass, 0.4);
        assert!(!take_beat(&latest).onset);
    }
}
