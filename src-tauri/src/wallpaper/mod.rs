pub mod motion;
pub mod proxy;
pub mod resolver;
pub mod videos;

use crate::contract::Track;
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::AppHandle;

const REPLAY_SECONDS: u64 = 3;

static LAST: Mutex<Option<crate::contract::WallpaperMedia>> = Mutex::new(None);
static LAST_SONG: Mutex<Option<(String, crate::contract::WallpaperMedia)>> = Mutex::new(None);

fn song_key(track: &Track) -> String {
    format!("{}|{}", track.title.trim(), track.artist.trim()).to_lowercase()
}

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
    if !crate::windows::engine::shows_ours(&settings.wallpaper) {
        if state.is_current(generation) {
            if let Ok(mut last) = LAST.lock() {
                *last = None;
            }
            events::emit(app, Event::WallpaperMedia(None));
        }
        return;
    }
    let media = if let Some(path) = settings.wallpaper.custom_video.as_deref() {
        Some(custom_media(path))
    } else if settings.wallpaper.use_music_video {
        let key = song_key(track);
        let known = LAST_SONG
            .lock()
            .ok()
            .and_then(|last| last.clone())
            .filter(|(song, _)| *song == key)
            .map(|(_, media)| media);
        match known {
            Some(media) => Some(media),
            None => {
                let found = resolver::video(state, track).await;
                if let (Some(media), Ok(mut last)) = (found.as_ref(), LAST_SONG.lock()) {
                    *last = Some((key, media.clone()));
                }
                found
            }
        }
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

pub fn republish(app: &AppHandle, state: &Arc<AppState>) {
    let Some(track) = state.now_playing().track else {
        return refresh_custom(app, state);
    };
    let generation = state.generation_now();
    let app = app.clone();
    let state = state.clone();
    tokio::spawn(async move {
        publish(&app, &state, &track, generation).await;
    });
}

pub async fn other_clip(app: &AppHandle, state: &AppState) -> bool {
    let Some(track) = state.now_playing().track else {
        return false;
    };
    let Some(media) = resolver::other_clip(state, &track).await else {
        return false;
    };
    if let Ok(mut last) = LAST.lock() {
        *last = Some(media.clone());
    }
    if let Ok(mut last) = LAST_SONG.lock() {
        *last = Some((song_key(&track), media.clone()));
    }
    events::emit(app, Event::WallpaperMedia(Some(media)));
    true
}

pub fn custom_media(path: &str) -> crate::contract::WallpaperMedia {
    crate::contract::WallpaperMedia {
        kind: crate::contract::WallpaperKind::Video,
        url: videos::asset_url(path),
    }
}

pub fn refresh_custom(app: &AppHandle, state: &AppState) {
    let settings = state.settings();
    let Some(path) = settings.wallpaper.custom_video.as_deref() else {
        return;
    };
    let media = Some(custom_media(path));
    if let Ok(mut last) = LAST.lock() {
        last.clone_from(&media);
    }
    events::emit(app, Event::WallpaperMedia(media));
}
