pub mod proxy;
pub mod resolver;

use crate::contract::Track;
use crate::events::{self, Event};
use crate::state::AppState;
use tauri::AppHandle;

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
        events::emit(app, Event::WallpaperMedia(media));
    }
}
