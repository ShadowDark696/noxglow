pub mod resolver;

use crate::contract::Track;
use crate::events::{self, Event};
use crate::state::AppState;
use std::path::PathBuf;
use tauri::AppHandle;

pub async fn publish(
    app: &AppHandle,
    state: &AppState,
    track: &Track,
    artwork: Option<PathBuf>,
    generation: u64,
) {
    let settings = state.settings();
    if !settings.wallpaper.enabled {
        if state.is_current(generation) {
            events::emit(app, Event::WallpaperMedia(None));
        }
        return;
    }
    let media = if settings.wallpaper.use_music_video {
        resolver::video(track).or_else(|| resolver::image(app, track, artwork.as_deref()))
    } else {
        resolver::image(app, track, artwork.as_deref())
    };
    if state.is_current(generation) {
        events::emit(app, Event::WallpaperMedia(media));
    }
}
