use crate::contract::{
    Album, BeatFrame, Conflict, LibraryChange, LyricSyncStatus, Lyrics, NowPlaying, Palette,
    PowerState, Settings, Track, WallpaperMedia,
};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter, Manager};

static MAIN: OnceLock<AppHandle> = OnceLock::new();

pub enum Event {
    NowPlaying(NowPlaying),
    Palette(Palette),
    Beat(BeatFrame),
    Lyrics(Option<Lyrics>),
    ArtistAlbums(Vec<Album>),
    UpNext(Vec<Track>),
    WallpaperMedia(Option<WallpaperMedia>),
    Settings(Box<Settings>),
    Power(PowerState),
    Conflict(Conflict),
    LyricSync(LyricSyncStatus),
    GuestRequests(Vec<crate::contract::GuestRequest>),
    GuestLink(crate::contract::GuestLink),
    PartyQueue(Vec<Track>),
    LibraryChanged(LibraryChange),
    ToggleLyrics,
}

pub fn install(app: &AppHandle) {
    let _ = MAIN.set(app.clone());
}

pub fn on_main(app: &AppHandle, task: impl FnOnce(&AppHandle) + Send + 'static) {
    let result = app.run_on_main_thread(move || {
        if let Some(main) = MAIN.get() {
            task(main);
        }
    });
    if let Err(error) = result {
        tracing::warn!(%error, "main thread task failed");
    }
}

pub fn emit(app: &AppHandle, event: Event) {
    on_main(app, move |main| deliver(main, event));
}

fn deliver(app: &AppHandle, event: Event) {
    if let Event::NowPlaying(playing) = &event {
        if let Some(state) = app.try_state::<std::sync::Arc<crate::state::AppState>>() {
            crate::playlists::plays::observe_now_playing(state.inner(), playing.clone());
        }
    }
    let (name, payload) = event.into_parts();
    crate::tv::publish(name, &payload);
    if let Err(error) = app.emit(name, payload) {
        tracing::warn!(%error, "event delivery failed");
    }
}

impl Event {
    fn into_parts(self) -> (&'static str, serde_json::Value) {
        let (name, payload) = match self {
            Event::NowPlaying(payload) => ("now-playing", serde_json::to_value(payload)),
            Event::Palette(payload) => ("palette", serde_json::to_value(payload)),
            Event::Beat(payload) => ("beat", serde_json::to_value(payload)),
            Event::Lyrics(payload) => ("lyrics", serde_json::to_value(payload)),
            Event::ArtistAlbums(payload) => ("artist-albums", serde_json::to_value(payload)),
            Event::UpNext(payload) => ("up-next", serde_json::to_value(payload)),
            Event::WallpaperMedia(payload) => ("wallpaper-media", serde_json::to_value(payload)),
            Event::Settings(payload) => ("settings", serde_json::to_value(payload)),
            Event::Power(payload) => ("power", serde_json::to_value(payload)),
            Event::Conflict(payload) => ("conflict", serde_json::to_value(payload)),
            Event::LyricSync(payload) => ("lyric-sync", serde_json::to_value(payload)),
            Event::GuestRequests(payload) => ("guest-requests", serde_json::to_value(payload)),
            Event::GuestLink(payload) => ("guest-link", serde_json::to_value(payload)),
            Event::PartyQueue(payload) => ("party-queue-changed", serde_json::to_value(payload)),
            Event::LibraryChanged(payload) => ("library-changed", serde_json::to_value(payload)),
            Event::ToggleLyrics => ("toggle-lyrics", Ok(serde_json::Value::Null)),
        };
        let payload = payload.unwrap_or_else(|error| {
            tracing::warn!(%error, event = name, "event payload could not be serialized");
            serde_json::Value::Null
        });
        (name, payload)
    }
}
