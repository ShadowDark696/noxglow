use crate::contract::{NowPlaying, RepeatMode, SourceId, Track};
use crate::error::{AppError, Result};
use crate::media::{Candidate, MediaSource};
use crate::state::now_ms;
use std::sync::Mutex;
use windows::core::Interface;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Storage::Streams::{DataReader, IInputStream};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

pub struct WindowsMedia {
    sticky: Mutex<Option<String>>,
}

pub static WINDOWS_MEDIA: WindowsMedia = WindowsMedia {
    sticky: Mutex::new(None),
};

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
    crate::media::is_browser_app(&app_id(session))
}

fn session_title(session: &Session) -> Option<String> {
    let properties = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let title = properties
        .Title()
        .map(|value| value.to_string_lossy())
        .unwrap_or_default();
    (!title.trim().is_empty()).then_some(title)
}

fn usable(session: &Session) -> bool {
    if is_own(session) {
        return false;
    }
    if !is_browser(session) {
        return true;
    }
    let Some(title) = session_title(session) else {
        return false;
    };
    crate::media::resolve_browser_source(
        &app_id(session),
        &title,
        crate::media::browser_bridge::last_track(),
    )
    .is_some()
}

fn app_id(session: &Session) -> String {
    session
        .SourceAppUserModelId()
        .map(|value| value.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

fn is_own(session: &Session) -> bool {
    app_id(session).contains("noxglow")
}

fn sessions_of(manager: &Manager) -> Vec<Session> {
    let mut list = Vec::new();
    let Ok(sessions) = manager.GetSessions() else {
        return list;
    };
    let Ok(size) = sessions.Size() else {
        return list;
    };
    for index in 0..size {
        if let Ok(session) = sessions.GetAt(index) {
            list.push(session);
        }
    }
    list
}

fn descriptor(session: &Session, sticky: Option<&str>) -> Option<Candidate> {
    if is_own(session) {
        return None;
    }
    let title = session_title(session).unwrap_or_default();
    let confirmed = crate::media::resolve_browser_source(
        &app_id(session),
        &title,
        crate::media::browser_bridge::last_track(),
    )
    .is_some();
    if !confirmed {
        return None;
    }
    let id = app_id(session);
    Some(Candidate {
        sticky: sticky == Some(id.as_str()),
        app_id: id,
        title,
        playing: is_playing(session),
    })
}

fn pick(sessions: &[Session], sticky: Option<&str>) -> Option<Session> {
    let mut ordered: Vec<Session> = Vec::new();
    let mut candidates: Vec<Candidate> = Vec::new();
    for session in sessions {
        let Some(candidate) = descriptor(session, sticky) else {
            continue;
        };
        candidates.push(candidate);
        ordered.push(session.clone());
    }
    let index =
        crate::media::choose_candidate(&candidates, crate::media::browser_bridge::last_track())?;
    ordered.into_iter().nth(index)
}

fn request_session(sticky: &Mutex<Option<String>>) -> Result<Session> {
    initialize_com();
    let manager: Manager = Manager::RequestAsync()
        .map_err(map_error)?
        .join()
        .map_err(map_error)?;
    let previous = sticky.lock().ok().and_then(|slot| slot.clone());
    let chosen = pick(&sessions_of(&manager), previous.as_deref())
        .or_else(|| manager.GetCurrentSession().ok().filter(usable));
    let session = chosen.ok_or(AppError::NoSession)?;
    if let Ok(mut slot) = sticky.lock() {
        *slot = Some(app_id(&session));
    }
    Ok(session)
}

fn active_session(sticky: &Mutex<Option<String>>) -> Result<Session> {
    let mut last = AppError::NoSession;
    for attempt in 0..2 {
        match request_session(sticky) {
            Ok(session) => return Ok(session),
            Err(error) => {
                last = error;
                if attempt == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
            }
        }
    }
    if let Ok(mut slot) = sticky.lock() {
        *slot = None;
    }
    Err(last)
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
    let reported = crate::media::browser_bridge::last_track();
    let Some(source) = crate::media::resolve_browser_source(&app_id, &title, reported) else {
        tracing::debug!(app_id, "browser session without a confirmed tab");
        return None;
    };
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
        return span(0, 0, 0, None, now);
    };
    let start = timeline
        .StartTime()
        .map(|value| value.Duration)
        .unwrap_or(0);
    let end = timeline.EndTime().map(|value| value.Duration).unwrap_or(0);
    let position = timeline.Position().map(|value| value.Duration).unwrap_or(0);
    let updated = timeline
        .LastUpdatedTime()
        .map(|value| value.UniversalTime)
        .ok();
    span(start, end, position, updated, now)
}

fn span(start: i64, end: i64, position: i64, updated: Option<i64>, now: i64) -> Timeline {
    let updated_ms = updated
        .map(|ticks| (ticks - UNIX_EPOCH_TICKS) / TICKS_PER_MS)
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
    short_name(&id)
}

fn short_name(id: &str) -> String {
    let tail = id.rsplit(['\\', '!']).next().unwrap_or(id);
    let name = tail.trim_end_matches(".exe").trim_end_matches(".EXE");
    let short = name.rsplit('.').next().unwrap_or(name);
    if short.is_empty() {
        "Otra app".into()
    } else {
        short.to_string()
    }
}

fn same_playback(session: &Session) -> bool {
    let Some((_, reported)) = crate::media::browser_bridge::last_track() else {
        return false;
    };
    is_browser(session)
        && session_title(session).is_some_and(|title| crate::media::same_title(&title, &reported))
}

fn elsewhere(here_is_browser: bool) -> Option<Session> {
    initialize_com();
    let manager: Manager = Manager::RequestAsync().ok()?.join().ok()?;
    let sessions = manager.GetSessions().ok()?;
    let size = sessions.Size().ok()?;
    (0..size)
        .filter_map(|index| sessions.GetAt(index).ok())
        .find(|session| {
            is_playing(session) && usable(session) && !(here_is_browser && same_playback(session))
        })
}

fn apply<F>(sticky: &Mutex<Option<String>>, action: F) -> Result<()>
where
    F: FnOnce(&Session) -> windows::core::Result<bool>,
{
    let session = active_session(sticky)?;
    let accepted = action(&session).map_err(map_error)?;
    if accepted {
        Ok(())
    } else {
        Err(AppError::Message("media app rejected the control".into()))
    }
}

impl MediaSource for WindowsMedia {
    fn now_playing(&self) -> Result<NowPlaying> {
        let session = active_session(&self.sticky)?;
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
            track_gain: 0.0,
        })
    }

    fn playing_elsewhere(&self, here_is_browser: bool) -> Option<String> {
        elsewhere(here_is_browser).map(|session| app_name(&session))
    }

    fn unconfirmed_browser(&self) -> Option<String> {
        if crate::media::browser_bridge::is_connected() {
            return None;
        }
        initialize_com();
        let manager: Manager = Manager::RequestAsync().ok()?.join().ok()?;
        sessions_of(&manager)
            .into_iter()
            .find(|session| is_browser(session) && is_playing(session) && !is_own(session))
            .map(|session| app_name(&session))
    }

    fn pause_elsewhere(&self, here_is_browser: bool) -> Result<()> {
        let Some(session) = elsewhere(here_is_browser) else {
            return Ok(());
        };
        session
            .TryPauseAsync()
            .and_then(|operation| operation.join())
            .map_err(map_error)?;
        Ok(())
    }

    fn artwork(&self) -> Option<Vec<u8>> {
        let session = active_session(&self.sticky).ok()?;
        thumbnail(&session)
    }

    fn play_pause(&self) -> Result<()> {
        apply(&self.sticky, |session| {
            session.TryTogglePlayPauseAsync()?.join()
        })
    }

    fn next(&self) -> Result<()> {
        apply(&self.sticky, |session| session.TrySkipNextAsync()?.join())
    }

    fn previous(&self) -> Result<()> {
        apply(&self.sticky, |session| {
            session.TrySkipPreviousAsync()?.join()
        })
    }

    fn seek(&self, position_ms: u64) -> Result<()> {
        let session = active_session(&self.sticky)?;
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
        apply(&self.sticky, |session| {
            let info = session.GetPlaybackInfo()?;
            if info.IsShuffleActive()?.Value().unwrap_or(false) == value {
                return Ok(true);
            }
            session.TryChangeShuffleActiveAsync(value)?.join()
        })
    }

    fn set_repeat(&self, value: RepeatMode) -> Result<()> {
        let session = active_session(&self.sticky)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_700_000_000_000;

    #[test]
    fn app_names_lose_paths_packages_and_extensions() {
        assert_eq!(short_name("Spotify.exe"), "Spotify");
        assert_eq!(short_name("C:\\Program Files\\VideoLAN\\vlc.EXE"), "vlc");
        assert_eq!(
            short_name("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"),
            "Spotify"
        );
        assert_eq!(
            short_name("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic"),
            "ZuneMusic"
        );
    }

    #[test]
    fn a_blank_app_id_still_gets_a_name() {
        assert_eq!(short_name(""), "Otra app");
    }

    #[test]
    fn position_and_duration_count_from_the_start_time() {
        let ms = TICKS_PER_MS;
        let timeline = span(10_000 * ms, 190_000 * ms, 15_000 * ms, None, NOW);
        assert_eq!(timeline.position_ms, 5_000);
        assert_eq!(timeline.duration_ms, 180_000);
    }

    #[test]
    fn a_position_before_the_start_is_zero() {
        let timeline = span(5_000 * TICKS_PER_MS, 0, 0, None, NOW);
        assert_eq!(timeline.position_ms, 0);
        assert_eq!(timeline.duration_ms, 0);
    }

    #[test]
    fn the_update_time_comes_from_windows_ticks() {
        let ticks = UNIX_EPOCH_TICKS + (NOW - 1_000) * TICKS_PER_MS;
        assert_eq!(span(0, 0, 0, Some(ticks), NOW).updated_ms, NOW - 1_000);
    }

    #[test]
    fn missing_or_future_update_times_fall_back_to_now() {
        let future = UNIX_EPOCH_TICKS + (NOW + 60_000) * TICKS_PER_MS;
        assert_eq!(span(0, 0, 0, None, NOW).updated_ms, NOW);
        assert_eq!(span(0, 0, 0, Some(future), NOW).updated_ms, NOW);
        assert_eq!(span(0, 0, 0, Some(0), NOW).updated_ms, NOW);
    }
}
