use crate::contract::{NowPlaying, RepeatMode, SourceId, Track};
use crate::error::{AppError, Result};
use crate::media::MediaSource;
use crate::state::now_ms;
use std::process::Command;

pub struct AppleScriptMedia;

const MUSIC: &str = "Music";
const SPOTIFY: &str = "Spotify";

fn run(script: &str) -> Option<String> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn is_running(app: &str) -> bool {
    run(&format!("application \"{app}\" is running")) == Some("true".into())
}

fn active_app() -> Option<&'static str> {
    if is_running(SPOTIFY) {
        return Some(SPOTIFY);
    }
    if is_running(MUSIC) {
        return Some(MUSIC);
    }
    None
}

fn tell(app: &str, body: &str) -> Option<String> {
    run(&format!("tell application \"{app}\" to {body}"))
}

fn track_field(app: &str, field: &str) -> String {
    tell(app, &format!("{field} of current track as string")).unwrap_or_default()
}

fn playback_state(app: &str) -> String {
    tell(app, "player state as string").unwrap_or_else(|| "stopped".into())
}

impl MediaSource for AppleScriptMedia {
    fn now_playing(&self) -> Result<NowPlaying> {
        let app = active_app().ok_or(AppError::NoSession)?;
        let title = track_field(app, "name");
        if title.is_empty() {
            return Err(AppError::NoSession);
        }
        let artist = track_field(app, "artist");
        let album = track_field(app, "album");
        let duration_ms = track_field(app, "duration")
            .parse::<f64>()
            .map(|value| (value * 1000.0) as u64)
            .unwrap_or(0);
        let position_ms = tell(app, "player position as string")
            .and_then(|value| value.parse::<f64>().ok())
            .map(|value| (value * 1000.0) as u64)
            .unwrap_or(0);
        let state = playback_state(app);
        Ok(NowPlaying {
            track: Some(Track {
                id: crate::art::cache::cache_key(&format!("{app}|{title}|{artist}|{album}")),
                source: if app == SPOTIFY {
                    SourceId::Spotify
                } else {
                    SourceId::Apple
                },
                title,
                artist,
                album,
                artwork_url: None,
                duration_ms,
                explicit: false,
            }),
            is_playing: state == "playing",
            position_ms,
            updated_at: now_ms(),
            shuffle: tell(app, "shuffle enabled as string") == Some("true".into()),
            repeat: RepeatMode::Off,
            volume: 0.7,
            liked: false,
            track_gain: 0.0,
        })
    }

    fn artwork(&self) -> Option<Vec<u8>> {
        None
    }

    fn play_pause(&self) -> Result<()> {
        let app = active_app().ok_or(AppError::NoSession)?;
        tell(app, "playpause").ok_or_else(|| AppError::Message("playpause failed".into()))?;
        Ok(())
    }

    fn next(&self) -> Result<()> {
        let app = active_app().ok_or(AppError::NoSession)?;
        tell(app, "next track").ok_or_else(|| AppError::Message("next failed".into()))?;
        Ok(())
    }

    fn previous(&self) -> Result<()> {
        let app = active_app().ok_or(AppError::NoSession)?;
        tell(app, "previous track").ok_or_else(|| AppError::Message("previous failed".into()))?;
        Ok(())
    }

    fn seek(&self, position_ms: u64) -> Result<()> {
        let app = active_app().ok_or(AppError::NoSession)?;
        let seconds = position_ms as f64 / 1000.0;
        tell(app, &format!("set player position to {seconds}"))
            .ok_or_else(|| AppError::Message("seek failed".into()))?;
        Ok(())
    }

    fn set_shuffle(&self, value: bool) -> Result<()> {
        let app = active_app().ok_or(AppError::NoSession)?;
        tell(app, &format!("set shuffle enabled to {value}"))
            .ok_or_else(|| AppError::Message("shuffle failed".into()))?;
        Ok(())
    }

    fn set_repeat(&self, _value: RepeatMode) -> Result<()> {
        Err(AppError::NotConfigured("repeat on macOS".into()))
    }
}
