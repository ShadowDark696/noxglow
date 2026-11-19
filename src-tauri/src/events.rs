use crate::contract::{
    Album, BeatFrame, Lyrics, NowPlaying, Palette, PowerState, Settings, Track, WallpaperMedia,
};
use tauri::{AppHandle, Emitter};

pub enum Event {
    NowPlaying(NowPlaying),
    Palette(Palette),
    Beat(BeatFrame),
    Lyrics(Option<Lyrics>),
    ArtistAlbums(Vec<Album>),
    UpNext(Vec<Track>),
    WallpaperMedia(Option<WallpaperMedia>),
    Settings(Settings),
    Power(PowerState),
}

pub fn emit(app: &AppHandle, event: Event) {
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
    };
    if let Err(error) = result {
        tracing::warn!(%error, "event delivery failed");
    }
}
