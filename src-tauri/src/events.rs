use crate::contract::{
    Album, BeatFrame, Conflict, LyricSyncStatus, Lyrics, NowPlaying, Palette, PowerState, Settings,
    Track, WallpaperMedia,
};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter};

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
    let result = match event {
        Event::NowPlaying(payload) => app.emit("now-playing", payload),
        Event::Palette(payload) => app.emit("palette", payload),
        Event::Beat(payload) => app.emit("beat", payload),
        Event::Lyrics(payload) => app.emit("lyrics", payload),
        Event::ArtistAlbums(payload) => app.emit("artist-albums", payload),
        Event::UpNext(payload) => app.emit("up-next", payload),
        Event::WallpaperMedia(payload) => app.emit("wallpaper-media", payload),
        Event::Settings(payload) => app.emit("settings", payload),
        Event::Power(payload) => app.emit("power", payload),
        Event::Conflict(payload) => app.emit("conflict", payload),
        Event::LyricSync(payload) => app.emit("lyric-sync", payload),
        Event::GuestRequests(payload) => app.emit("guest-requests", payload),
        Event::GuestLink(payload) => app.emit("guest-link", payload),
        Event::ToggleLyrics => app.emit("toggle-lyrics", ()),
    };
    if let Err(error) = result {
        tracing::warn!(%error, "event delivery failed");
    }
}
