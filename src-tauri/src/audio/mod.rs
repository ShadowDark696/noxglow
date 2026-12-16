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
