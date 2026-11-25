use crate::contract::{NowPlaying, RepeatMode, SourceId, Track};
use crate::error::{AppError, Result};
use crate::media::MediaSource;
use crate::state::now_ms;
use windows::core::Interface;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Storage::Streams::{DataReader, IInputStream};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

pub struct WindowsMedia;

const TICKS_PER_MS: i64 = 10_000;
const UNIX_EPOCH_TICKS: i64 = 116_444_736_000_000_000;

fn map_error(error: windows::core::Error) -> AppError {
    AppError::Message(format!("gsmtc: {error}"))
}

fn initialize_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

fn is_playing(session: &Session) -> bool {
    session
        .GetPlaybackInfo()
        .ok()
        .and_then(|info| info.PlaybackStatus().ok())
        .map(|status| status == PlaybackStatus::Playing)
        .unwrap_or(false)
}

fn is_browser(session: &Session) -> bool {
    let app_id = session
        .SourceAppUserModelId()
        .map(|value| value.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    [
        "chrome", "edge", "opera", "brave", "firefox", "vivaldi", "browser",
    ]
    .iter()
    .any(|name| app_id.contains(name))
}

fn usable(session: &Session) -> bool {
    !(crate::media::browser_bridge::is_connected() && is_browser(session))
}

fn active_session() -> Result<Session> {
    initialize_com();
    let manager: Manager = Manager::RequestAsync()
        .map_err(map_error)?
        .join()
        .map_err(map_error)?;
    if let Ok(sessions) = manager.GetSessions() {
        if let Ok(size) = sessions.Size() {
            for index in 0..size {
                if let Ok(candidate) = sessions.GetAt(index) {
                    if is_playing(&candidate) && usable(&candidate) {
                        return Ok(candidate);
                    }
                }
            }
        }
    }
    manager
        .GetCurrentSession()
        .ok()
        .filter(usable)
        .ok_or(AppError::NoSession)
}

fn read_track(session: &Session) -> Option<Track> {
    let properties = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let title = properties
        .Title()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    if title.trim().is_empty() {
        return None;
    }
    let artist = properties
        .Artist()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    let album = properties
        .AlbumTitle()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    let app_id = session
        .SourceAppUserModelId()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    let duration_ms = timeline(session).duration_ms;
    let source = SourceId::from_app_id(&app_id);
    if source == SourceId::Auto {
        tracing::debug!(app_id, "media app not recognized");
    }
    Some(Track {
        id: crate::art::cache::cache_key(&format!("gsmtc|{app_id}|{title}|{artist}|{album}")),
        source,
        title,
        artist,
        album,
        artwork_url: None,
        duration_ms,
        explicit: false,
    })
}

struct Timeline {
    position_ms: u64,
    duration_ms: u64,
    updated_ms: i64,
}

fn timeline(session: &Session) -> Timeline {
    let now = now_ms();
    let Ok(timeline) = session.GetTimelineProperties() else {
        return Timeline {
            position_ms: 0,
            duration_ms: 0,
            updated_ms: now,
        };
    };
    let start = timeline
        .StartTime()
        .map(|value| value.Duration)
        .unwrap_or(0);
    let end = timeline.EndTime().map(|value| value.Duration).unwrap_or(0);
    let position = timeline.Position().map(|value| value.Duration).unwrap_or(0);
    let updated_ms = timeline
        .LastUpdatedTime()
        .map(|value| (value.UniversalTime - UNIX_EPOCH_TICKS) / TICKS_PER_MS)
        .ok()
        .filter(|value| *value > 0 && *value <= now)
        .unwrap_or(now);
    Timeline {
        position_ms: ((position - start).max(0) / TICKS_PER_MS) as u64,
        duration_ms: ((end - start).max(0) / TICKS_PER_MS) as u64,
        updated_ms,
    }
}

fn thumbnail(session: &Session) -> Option<Vec<u8>> {
    let properties = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let reference = properties.Thumbnail().ok()?;
    let stream = reference.OpenReadAsync().ok()?.join().ok()?;
    let size = stream.Size().ok()? as usize;
    if size == 0 || size > 12 * 1024 * 1024 {
        return None;
    }
    let input = stream.cast::<IInputStream>().ok()?;
    let reader = DataReader::CreateDataReader(&input).ok()?;
    reader.LoadAsync(size as u32).ok()?.join().ok()?;
    let mut buffer = vec![0u8; size];
    reader.ReadBytes(&mut buffer).ok()?;
    Some(buffer)
}

fn app_name(session: &Session) -> String {
    let id = session
        .SourceAppUserModelId()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    let tail = id.rsplit(['\\', '!']).next().unwrap_or(&id);
    let name = tail.trim_end_matches(".exe").trim_end_matches(".EXE");
    let short = name.rsplit('.').next().unwrap_or(name);
    if short.is_empty() {
        "Otra app".into()
    } else {
        short.to_string()
    }
}

fn elsewhere() -> Option<Session> {
    initialize_com();
    let manager: Manager = Manager::RequestAsync().ok()?.join().ok()?;
    let sessions = manager.GetSessions().ok()?;
    let size = sessions.Size().ok()?;
    (0..size)
        .filter_map(|index| sessions.GetAt(index).ok())
        .find(|session| is_playing(session) && usable(session))
}

fn apply<F>(action: F) -> Result<()>
where
    F: FnOnce(&Session) -> windows::core::Result<bool>,
{
    let session = active_session()?;
    let accepted = action(&session).map_err(map_error)?;
    if accepted {
        Ok(())
    } else {
        Err(AppError::Message("media app rejected the control".into()))
    }
}

impl MediaSource for WindowsMedia {
    fn now_playing(&self) -> Result<NowPlaying> {
        let session = active_session()?;
        let Some(track) = read_track(&session) else {
            return Err(AppError::NoSession);
        };
        let playing = is_playing(&session);
        let info = session.GetPlaybackInfo().ok();
        let shuffle = info
            .as_ref()
            .and_then(|value| value.IsShuffleActive().ok())
            .and_then(|reference| reference.Value().ok())
            .unwrap_or(false);
        let timeline = timeline(&session);
        Ok(NowPlaying {
            track: Some(track),
            is_playing: playing,
            position_ms: timeline.position_ms,
            updated_at: timeline.updated_ms,
            shuffle,
            repeat: RepeatMode::Off,
            volume: 0.7,
            liked: false,
        })
    }

    fn playing_elsewhere(&self) -> Option<String> {
        elsewhere().map(|session| app_name(&session))
    }

    fn pause_elsewhere(&self) -> Result<()> {
        let Some(session) = elsewhere() else {
            return Ok(());
        };
        session
            .TryPauseAsync()
            .and_then(|operation| operation.join())
            .map_err(map_error)?;
        Ok(())
    }

    fn artwork(&self) -> Option<Vec<u8>> {
        let session = active_session().ok()?;
        thumbnail(&session)
    }

    fn play_pause(&self) -> Result<()> {
        apply(|session| session.TryTogglePlayPauseAsync()?.join())
    }

    fn next(&self) -> Result<()> {
        apply(|session| session.TrySkipNextAsync()?.join())
    }

    fn previous(&self) -> Result<()> {
        apply(|session| session.TrySkipPreviousAsync()?.join())
    }

    fn seek(&self, position_ms: u64) -> Result<()> {
        let session = active_session()?;
        let start = session
            .GetTimelineProperties()
            .ok()
            .and_then(|timeline| timeline.StartTime().ok())
            .map(|value| value.Duration)
            .unwrap_or(0);
        let ticks = start + (position_ms as i64) * TICKS_PER_MS;
        let accepted = session
            .TryChangePlaybackPositionAsync(ticks)
            .map_err(map_error)?
            .join()
            .map_err(map_error)?;
        if accepted {
            Ok(())
        } else {
            Err(AppError::Message("seek rejected".into()))
        }
    }

    fn set_shuffle(&self, value: bool) -> Result<()> {
        apply(|session| {
            let info = session.GetPlaybackInfo()?;
            if info.IsShuffleActive()?.Value().unwrap_or(false) == value {
                return Ok(true);
            }
            session.TryChangeShuffleActiveAsync(value)?.join()
        })
    }

    fn set_repeat(&self, value: RepeatMode) -> Result<()> {
        let session = active_session()?;
        let mode = match value {
            RepeatMode::Off => windows::Media::MediaPlaybackAutoRepeatMode::None,
            RepeatMode::One => windows::Media::MediaPlaybackAutoRepeatMode::Track,
            RepeatMode::All => windows::Media::MediaPlaybackAutoRepeatMode::List,
        };
        let accepted = session
            .TryChangeAutoRepeatModeAsync(mode)
            .map_err(map_error)?
            .join()
            .map_err(map_error)?;
        if accepted {
            Ok(())
        } else {
            Err(AppError::Message("repeat change rejected".into()))
        }
    }
}
