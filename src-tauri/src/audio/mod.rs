pub mod analyzer;
#[cfg(target_os = "windows")]
pub mod app_tap;
pub mod capture;
pub mod effects;
pub mod eq;
mod fft;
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
        let mut interval = tokio::time::interval(Duration::from_millis(16));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            let state = app.state::<Arc<AppState>>();
            let playing = state.now_playing().is_playing;
            paused.store(!playing, Ordering::Relaxed);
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
