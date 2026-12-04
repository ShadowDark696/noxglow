use crate::contract::{NowPlaying, RepeatMode, SourceId, Track};
use crate::error::{AppError, Result};
use crate::media::MediaSource;
use crate::state::now_ms;
use std::process::Command;

pub struct MprisMedia;

fn run(args: &[&str]) -> Option<String> {
    let output = Command::new("playerctl").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn metadata(field: &str) -> String {
    run(&["metadata", "--format", &format!("{{{{{field}}}}}")]).unwrap_or_default()
}

impl MediaSource for MprisMedia {
    fn now_playing(&self) -> Result<NowPlaying> {
        if run(&["status"]).is_none() {
            return Err(AppError::NoSession);
        }
        let title = metadata("title");
        if title.is_empty() {
            return Err(AppError::NoSession);
        }
        let artist = metadata("artist");
        let album = metadata("album");
        let player = run(&["metadata", "--format", "{{playerName}}"]).unwrap_or_default();
        let duration_ms = metadata("mpris:length")
            .parse::<u64>()
            .map(|micros| micros / 1000)
            .unwrap_or(0);
        let position_ms = run(&["position"])
            .and_then(|value| value.parse::<f64>().ok())
            .map(|seconds| (seconds * 1000.0) as u64)
            .unwrap_or(0);
        let status = run(&["status"]).unwrap_or_default();
        let source = if player.to_ascii_lowercase().contains("spotify") {
            SourceId::Spotify
        } else {
            SourceId::Auto
        };
        Ok(NowPlaying {
            track: Some(Track {
                id: crate::art::cache::cache_key(&format!("{player}|{title}|{artist}|{album}")),
                source,
                title,
                artist,
                album,
                artwork_url: metadata("mpris:artUrl").into_empty_option(),
                duration_ms,
                explicit: false,
            }),
            is_playing: status == "Playing",
            position_ms,
            updated_at: now_ms(),
            shuffle: run(&["shuffle"]).as_deref() == Some("On"),
            repeat: match run(&["loop"]).as_deref() {
                Some("Track") => RepeatMode::One,
                Some("Playlist") => RepeatMode::All,
                _ => RepeatMode::Off,
            },
            volume: 0.7,
            liked: false,
            track_gain: 0.0,
        })
    }

    fn artwork(&self) -> Option<Vec<u8>> {
        None
    }

    fn play_pause(&self) -> Result<()> {
        run(&["play-pause"])
            .map(|_| ())
            .ok_or_else(|| AppError::NoSession)
    }

    fn next(&self) -> Result<()> {
        run(&["next"])
            .map(|_| ())
            .ok_or_else(|| AppError::NoSession)
    }

    fn previous(&self) -> Result<()> {
        run(&["previous"])
            .map(|_| ())
            .ok_or_else(|| AppError::NoSession)
    }

    fn seek(&self, position_ms: u64) -> Result<()> {
        let seconds = format!("{:.3}", position_ms as f64 / 1000.0);
        run(&["position", &seconds])
            .map(|_| ())
            .ok_or_else(|| AppError::NoSession)
    }

    fn set_shuffle(&self, value: bool) -> Result<()> {
        let mode = if value { "On" } else { "Off" };
        run(&["shuffle", mode])
            .map(|_| ())
            .ok_or_else(|| AppError::NoSession)
    }

    fn set_repeat(&self, value: RepeatMode) -> Result<()> {
        let mode = match value {
            RepeatMode::Off => "None",
            RepeatMode::One => "Track",
            RepeatMode::All => "Playlist",
        };
        run(&["loop", mode])
            .map(|_| ())
            .ok_or_else(|| AppError::NoSession)
    }
}

trait IntoEmptyOption {
    fn into_empty_option(self) -> Option<String>;
}

impl IntoEmptyOption for String {
    fn into_empty_option(self) -> Option<String> {
        if self.is_empty() {
            None
        } else {
            Some(self)
        }
    }
}
