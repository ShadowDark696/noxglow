use crate::contract::{
    Album, BeatFrame, Conflict, LibraryChange, LyricSyncStatus, Lyrics, NowPlaying, Palette,
    PlayFailure, PowerState, Settings, Track, WallpaperMedia,
};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter, Manager};

static MAIN: OnceLock<AppHandle> = OnceLock::new();

pub enum Event {
    NowPlaying(NowPlaying),
    Palette(Palette),
    Beat(BeatFrame),
    Kick(BeatFrame),
    Lyrics(Option<Lyrics>),
    ArtistAlbums(Vec<Album>),
    UpNext(Vec<Track>),
    WallpaperMedia(Option<WallpaperMedia>),
    Settings(Box<Settings>),
    Power(PowerState),
    Conflict(Conflict),
    BrowserHint(String),
    LyricSync(LyricSyncStatus),
    GuestRequests(Vec<crate::contract::GuestRequest>),
    GuestLink(crate::contract::GuestLink),
    PartyQueue(Vec<Track>),
    LibraryChanged(LibraryChange),
    PlayFailed(PlayFailure),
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
    crate::windows::edge::hear(app, &event);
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
            Event::Kick(payload) => ("kick", serde_json::to_value(payload)),
            Event::Lyrics(payload) => ("lyrics", serde_json::to_value(payload)),
            Event::ArtistAlbums(payload) => ("artist-albums", serde_json::to_value(payload)),
            Event::UpNext(payload) => ("up-next", serde_json::to_value(payload)),
            Event::WallpaperMedia(payload) => ("wallpaper-media", serde_json::to_value(payload)),
            Event::Settings(payload) => ("settings", serde_json::to_value(payload)),
            Event::Power(payload) => ("power", serde_json::to_value(payload)),
            Event::Conflict(payload) => ("conflict", serde_json::to_value(payload)),
            Event::BrowserHint(payload) => ("browser-hint", serde_json::to_value(payload)),
            Event::LyricSync(payload) => ("lyric-sync", serde_json::to_value(payload)),
            Event::GuestRequests(payload) => ("guest-requests", serde_json::to_value(payload)),
            Event::GuestLink(payload) => ("guest-link", serde_json::to_value(payload)),
            Event::PartyQueue(payload) => ("party-queue-changed", serde_json::to_value(payload)),
            Event::LibraryChanged(payload) => ("library-changed", serde_json::to_value(payload)),
            Event::PlayFailed(payload) => ("play-failed", serde_json::to_value(payload)),
            Event::ToggleLyrics => ("toggle-lyrics", Ok(serde_json::Value::Null)),
        };
        let payload = payload.unwrap_or_else(|error| {
            tracing::warn!(%error, event = name, "event payload could not be serialized");
            serde_json::Value::Null
        });
        (name, payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(event: Event) -> (&'static str, serde_json::Value) {
        event.into_parts()
    }

    #[test]
    fn a_beat_travels_as_an_object() {
        let (name, payload) = parts(Event::Beat(BeatFrame::default()));
        assert_eq!(name, "beat");
        assert!(payload.is_object());
    }

    #[test]
    fn the_current_song_travels_as_an_object() {
        let (name, payload) = parts(Event::NowPlaying(NowPlaying::default()));
        assert_eq!(name, "now-playing");
        assert!(payload.is_object());
    }

    #[test]
    fn settings_travel_as_an_object() {
        let (name, payload) = parts(Event::Settings(Box::default()));
        assert_eq!(name, "settings");
        assert!(payload.is_object());
        assert_eq!(payload["version"], crate::contract::SETTINGS_VERSION);
    }

    #[test]
    fn the_power_state_travels_as_an_object() {
        let (name, payload) = parts(Event::Power(PowerState::default()));
        assert_eq!(name, "power");
        assert!(payload.is_object());
    }

    #[test]
    fn lists_travel_as_arrays() {
        assert_eq!(parts(Event::UpNext(Vec::new())).0, "up-next");
        assert!(parts(Event::UpNext(Vec::new())).1.is_array());
        assert_eq!(parts(Event::ArtistAlbums(Vec::new())).0, "artist-albums");
        assert!(parts(Event::ArtistAlbums(Vec::new())).1.is_array());
        assert_eq!(
            parts(Event::PartyQueue(Vec::new())).0,
            "party-queue-changed"
        );
        assert!(parts(Event::PartyQueue(Vec::new())).1.is_array());
        assert_eq!(parts(Event::GuestRequests(Vec::new())).0, "guest-requests");
        assert!(parts(Event::GuestRequests(Vec::new())).1.is_array());
    }

    #[test]
    fn empty_payloads_travel_as_null() {
        assert_eq!(
            parts(Event::Lyrics(None)),
            ("lyrics", serde_json::Value::Null)
        );
        assert_eq!(
            parts(Event::WallpaperMedia(None)),
            ("wallpaper-media", serde_json::Value::Null)
        );
        assert_eq!(
            parts(Event::ToggleLyrics),
            ("toggle-lyrics", serde_json::Value::Null)
        );
    }

    #[test]
    fn lyrics_with_text_travel_as_an_object() {
        let lyrics = Lyrics {
            synced: false,
            lines: vec![crate::contract::LyricLine {
                start_ms: 0,
                end_ms: 0,
                text: "line".into(),
                words: None,
                agent: None,
                background: None,
            }],
            source: "test".into(),
            timing_doubtful: None,
        };
        let (name, payload) = parts(Event::Lyrics(Some(lyrics)));
        assert_eq!(name, "lyrics");
        assert_eq!(payload["lines"][0]["text"], "line");
    }

    #[test]
    fn no_two_events_share_a_name() {
        let names = [
            parts(Event::NowPlaying(NowPlaying::default())).0,
            parts(Event::Beat(BeatFrame::default())).0,
            parts(Event::Kick(BeatFrame::default())).0,
            parts(Event::Lyrics(None)).0,
            parts(Event::UpNext(Vec::new())).0,
            parts(Event::ArtistAlbums(Vec::new())).0,
            parts(Event::WallpaperMedia(None)).0,
            parts(Event::Settings(Box::default())).0,
            parts(Event::Power(PowerState::default())).0,
            parts(Event::PartyQueue(Vec::new())).0,
            parts(Event::GuestRequests(Vec::new())).0,
            parts(Event::ToggleLyrics).0,
        ];
        let mut seen = names.to_vec();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), names.len());
    }
}
