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

use crate::contract::BeatFrame;
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager};

pub fn spawn(app: AppHandle) {
    let latest = Arc::new(Mutex::new(BeatFrame::default()));
    let paused = match capture::start(latest.clone()) {
        Ok(handle) => handle.paused,
        Err(error) => {
            tracing::warn!(%error, "beat capture unavailable");
            Arc::new(std::sync::atomic::AtomicBool::new(true))
        }
    };
    tokio::spawn(async move {
        loop {
            let state = app.state::<Arc<AppState>>();
            let playing = state.now_playing().is_playing;
            paused.store(!playing, Ordering::Relaxed);
            tokio::time::sleep(if playing {
                Duration::from_millis(16)
            } else {
                Duration::from_millis(500)
            })
            .await;
            if !playing {
                continue;
            }
            let frame = latest.lock().map(|value| *value).unwrap_or_default();
            if let Ok(mut slot) = state.last_beat.lock() {
                *slot = frame;
            }
            events::emit(&app, Event::Beat(frame));
        }
    });
}
