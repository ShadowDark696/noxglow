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

fn seconds_to_ms(text: &str) -> u64 {
    text.parse::<f64>()
        .map(|value| (value * 1000.0) as u64)
        .unwrap_or(0)
}

fn is_playing(state: &str) -> bool {
    state == "playing"
}

fn source_of(app: &str) -> SourceId {
    if app == SPOTIFY {
        SourceId::Spotify
    } else {
        SourceId::Apple
    }
}

fn seek_script(position_ms: u64) -> String {
    format!("set player position to {}", position_ms as f64 / 1000.0)
}

fn shuffle_query(app: &str) -> &'static str {
    if app == SPOTIFY {
        "shuffling as string"
    } else {
        "shuffle enabled as string"
    }
}

fn shuffle_script(app: &str, value: bool) -> String {
    if app == SPOTIFY {
        format!("set shuffling to {value}")
    } else {
        format!("set shuffle enabled to {value}")
    }
}

fn repeat_query(app: &str) -> &'static str {
    if app == SPOTIFY {
        "repeating as string"
    } else {
        "song repeat as string"
    }
}

fn parse_repeat(app: &str, text: &str) -> RepeatMode {
    if app == SPOTIFY {
        if text.trim() == "true" {
            RepeatMode::All
        } else {
            RepeatMode::Off
        }
    } else {
        match text.trim() {
            "one" => RepeatMode::One,
            "all" => RepeatMode::All,
            _ => RepeatMode::Off,
        }
    }
}

fn repeat_script(app: &str, value: RepeatMode) -> Option<String> {
    if app == SPOTIFY {
        return match value {
            RepeatMode::Off => Some("set repeating to false".into()),
            RepeatMode::All => Some("set repeating to true".into()),
            RepeatMode::One => None,
        };
    }
    let mode = match value {
        RepeatMode::Off => "off",
        RepeatMode::One => "one",
        RepeatMode::All => "all",
    };
    Some(format!("set song repeat to {mode}"))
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
        let duration_ms = seconds_to_ms(&track_field(app, "duration"));
        let position_ms =
            seconds_to_ms(&tell(app, "player position as string").unwrap_or_default());
        let state = playback_state(app);
        Ok(NowPlaying {
            track: Some(Track {
                id: crate::art::cache::cache_key(&format!("{app}|{title}|{artist}|{album}")),
                source: source_of(app),
                title,
                artist,
                album,
                artwork_url: None,
                duration_ms,
                explicit: false,
            }),
            is_playing: is_playing(&state),
            position_ms,
            updated_at: now_ms(),
            shuffle: tell(app, shuffle_query(app)) == Some("true".into()),
            repeat: parse_repeat(app, &tell(app, repeat_query(app)).unwrap_or_default()),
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
        tell(app, &seek_script(position_ms))
            .ok_or_else(|| AppError::Message("seek failed".into()))?;
        Ok(())
    }

    fn set_shuffle(&self, value: bool) -> Result<()> {
        let app = active_app().ok_or(AppError::NoSession)?;
        tell(app, &shuffle_script(app, value))
            .ok_or_else(|| AppError::Message("shuffle failed".into()))?;
        Ok(())
    }

    fn set_repeat(&self, value: RepeatMode) -> Result<()> {
        let app = active_app().ok_or(AppError::NoSession)?;
        let script = repeat_script(app, value)
            .ok_or_else(|| AppError::Message("repeat one is not available in Spotify".into()))?;
        tell(app, &script).ok_or_else(|| AppError::Message("repeat failed".into()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decimal_second_turns_into_milliseconds() {
        assert_eq!(seconds_to_ms("214.5"), 214_500);
        assert_eq!(seconds_to_ms("3"), 3_000);
        assert_eq!(seconds_to_ms("0"), 0);
    }

    #[test]
    fn a_broken_duration_counts_as_zero() {
        assert_eq!(seconds_to_ms(""), 0);
        assert_eq!(seconds_to_ms("unknown"), 0);
        assert_eq!(seconds_to_ms("NaN"), 0);
    }

    #[test]
    fn a_negative_position_never_wraps() {
        assert_eq!(seconds_to_ms("-4.5"), 0);
    }

    #[test]
    fn only_the_playing_state_counts_as_playing() {
        assert!(is_playing("playing"));
        assert!(!is_playing("paused"));
        assert!(!is_playing("stopped"));
        assert!(!is_playing("Playing"));
    }

    #[test]
    fn only_the_music_app_counts_as_apple() {
        assert_eq!(source_of("Spotify"), SourceId::Spotify);
        assert_eq!(source_of("Music"), SourceId::Apple);
        assert_eq!(source_of("Spotify Helper"), SourceId::Apple);
    }

    #[test]
    fn the_seek_script_uses_seconds() {
        assert_eq!(seek_script(1_500), "set player position to 1.5");
        assert_eq!(seek_script(250), "set player position to 0.25");
        assert_eq!(seek_script(2_000), "set player position to 2");
        assert_eq!(seek_script(0), "set player position to 0");
    }

    #[test]
    fn music_and_spotify_use_their_own_shuffle_properties() {
        assert_eq!(shuffle_query(MUSIC), "shuffle enabled as string");
        assert_eq!(shuffle_query(SPOTIFY), "shuffling as string");
        assert_eq!(shuffle_script(MUSIC, true), "set shuffle enabled to true");
        assert_eq!(shuffle_script(SPOTIFY, false), "set shuffling to false");
    }

    #[test]
    fn music_repeat_round_trips_every_mode() {
        for mode in [RepeatMode::Off, RepeatMode::One, RepeatMode::All] {
            let word = match mode {
                RepeatMode::Off => "off",
                RepeatMode::One => "one",
                RepeatMode::All => "all",
            };
            let script = repeat_script(MUSIC, mode).expect("music repeat");
            assert_eq!(script, format!("set song repeat to {word}"));
            assert_eq!(parse_repeat(MUSIC, word), mode);
        }
    }

    #[test]
    fn spotify_reads_and_sets_its_boolean_repeat() {
        assert_eq!(parse_repeat(SPOTIFY, "true"), RepeatMode::All);
        assert_eq!(parse_repeat(SPOTIFY, "false"), RepeatMode::Off);
        assert_eq!(
            repeat_script(SPOTIFY, RepeatMode::All).as_deref(),
            Some("set repeating to true")
        );
        assert_eq!(
            repeat_script(SPOTIFY, RepeatMode::Off).as_deref(),
            Some("set repeating to false")
        );
        assert!(repeat_script(SPOTIFY, RepeatMode::One).is_none());
    }

    #[test]
    fn unknown_repeat_text_falls_back_to_off() {
        assert_eq!(parse_repeat(MUSIC, ""), RepeatMode::Off);
        assert_eq!(parse_repeat(MUSIC, "stopped"), RepeatMode::Off);
        assert_eq!(parse_repeat(SPOTIFY, ""), RepeatMode::Off);
    }
}
