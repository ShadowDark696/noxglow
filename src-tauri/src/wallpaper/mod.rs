pub mod motion;
pub mod proxy;
pub mod resolver;

use crate::contract::Track;
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::Mutex;
use std::time::Duration;
use tauri::AppHandle;

const REPLAY_SECONDS: u64 = 3;

static LAST: Mutex<Option<crate::contract::WallpaperMedia>> = Mutex::new(None);

pub fn spawn_replay(app: AppHandle) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(REPLAY_SECONDS)).await;
            let media = LAST.lock().ok().and_then(|guard| guard.clone());
            if media.is_some() {
                events::emit(&app, Event::WallpaperMedia(media));
            }
        }
    });
}

pub async fn publish(app: &AppHandle, state: &AppState, track: &Track, generation: u64) {
    let settings = state.settings();
    if !settings.wallpaper.enabled {
        if state.is_current(generation) {
            events::emit(app, Event::WallpaperMedia(None));
        }
        return;
    }
    let media = if settings.wallpaper.use_music_video {
        resolver::video(state, track).await
    } else {
        None
    };
    if state.is_current(generation) {
        if let Ok(mut last) = LAST.lock() {
            last.clone_from(&media);
        }
        events::emit(app, Event::WallpaperMedia(media));
    }
}
