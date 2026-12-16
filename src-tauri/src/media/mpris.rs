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

fn micros_to_ms(text: &str) -> u64 {
    text.parse::<u64>().map(|micros| micros / 1000).unwrap_or(0)
}

fn seconds_to_ms(text: &str) -> u64 {
    text.parse::<f64>()
        .map(|seconds| (seconds * 1000.0) as u64)
        .unwrap_or(0)
}

fn source_of(player: &str) -> SourceId {
    if player.to_ascii_lowercase().contains("spotify") {
        SourceId::Spotify
    } else {
        SourceId::Auto
    }
}

fn repeat_of(value: Option<&str>) -> RepeatMode {
    match value {
        Some("Track") => RepeatMode::One,
        Some("Playlist") => RepeatMode::All,
        _ => RepeatMode::Off,
    }
}

fn shuffle_on(value: Option<&str>) -> bool {
    value == Some("On")
}

fn seek_seconds(position_ms: u64) -> String {
    format!("{:.3}", position_ms as f64 / 1000.0)
}

fn loop_mode(value: RepeatMode) -> &'static str {
    match value {
        RepeatMode::Off => "None",
        RepeatMode::One => "Track",
        RepeatMode::All => "Playlist",
    }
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
        let duration_ms = micros_to_ms(&metadata("mpris:length"));
        let position_ms = seconds_to_ms(&run(&["position"]).unwrap_or_default());
        let status = run(&["status"]).unwrap_or_default();
        let source = source_of(&player);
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
            shuffle: shuffle_on(run(&["shuffle"]).as_deref()),
            repeat: repeat_of(run(&["loop"]).as_deref()),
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
        let seconds = seek_seconds(position_ms);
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
        run(&["loop", loop_mode(value)])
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_microsecond_length_turns_into_milliseconds() {
        assert_eq!(micros_to_ms("214500000"), 214_500);
        assert_eq!(micros_to_ms("0"), 0);
    }

    #[test]
    fn a_broken_length_counts_as_zero() {
        assert_eq!(micros_to_ms(""), 0);
        assert_eq!(micros_to_ms("12.5"), 0);
        assert_eq!(micros_to_ms("-10"), 0);
    }

    #[test]
    fn position_seconds_turn_into_milliseconds() {
        assert_eq!(seconds_to_ms("12.25"), 12_250);
        assert_eq!(seconds_to_ms("nope"), 0);
    }

    #[test]
    fn the_player_name_decides_the_source() {
        assert_eq!(source_of("spotify"), SourceId::Spotify);
        assert_eq!(source_of("Spotify"), SourceId::Spotify);
        assert_eq!(source_of("Firefox"), SourceId::Auto);
    }

    #[test]
    fn only_the_exact_loop_values_map_to_a_repeat() {
        assert_eq!(repeat_of(Some("Track")), RepeatMode::One);
        assert_eq!(repeat_of(Some("Playlist")), RepeatMode::All);
        assert_eq!(repeat_of(Some("None")), RepeatMode::Off);
        assert_eq!(repeat_of(Some("track")), RepeatMode::Off);
        assert_eq!(repeat_of(None), RepeatMode::Off);
    }

    #[test]
    fn shuffle_is_on_only_for_the_on_value() {
        assert!(shuffle_on(Some("On")));
        assert!(!shuffle_on(Some("Off")));
        assert!(!shuffle_on(None));
    }

    #[test]
    fn every_repeat_mode_has_its_loop_value() {
        assert_eq!(loop_mode(RepeatMode::Off), "None");
        assert_eq!(loop_mode(RepeatMode::One), "Track");
        assert_eq!(loop_mode(RepeatMode::All), "Playlist");
    }

    #[test]
    fn the_seek_position_keeps_three_decimals() {
        assert_eq!(seek_seconds(1_500), "1.500");
        assert_eq!(seek_seconds(1_234), "1.234");
        assert_eq!(seek_seconds(0), "0.000");
    }

    #[test]
    fn only_an_empty_artwork_url_becomes_nothing() {
        assert!(String::new().into_empty_option().is_none());
        assert_eq!(
            String::from("https://img/x.jpg")
                .into_empty_option()
                .as_deref(),
            Some("https://img/x.jpg")
        );
        assert_eq!(String::from(" ").into_empty_option().as_deref(), Some(" "));
    }
}
