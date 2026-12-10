use crate::contract::{BeatFrame, NowPlaying, Palette, Settings};
use crate::error::Result;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Mutex, RwLock};
use tauri::{AppHandle, Manager};
use tokio_util::sync::CancellationToken;

const USER_AGENT: &str = concat!("Noxglow/", env!("CARGO_PKG_VERSION"));

pub struct AppState {
    pub now_playing: RwLock<NowPlaying>,
    pub palette: RwLock<Option<Palette>>,
    pub settings: RwLock<Settings>,
    pub cancel_song: Mutex<Option<CancellationToken>>,
    pub analysis_cancel: Mutex<Option<CancellationToken>>,
    pub library_watcher: Mutex<Option<notify::RecommendedWatcher>>,
    pub sleep_timer: Mutex<Option<CancellationToken>>,
    pub generation: AtomicU64,
    pub browser_active_until: AtomicI64,
    pub local_active: AtomicBool,
    pub last_beat: Mutex<BeatFrame>,
    pub queue: Mutex<crate::queue::Queue>,
    pub queue_hold_until: AtomicI64,
    pub prefetched: Mutex<Option<String>>,
    pub bridge_tx: tokio::sync::broadcast::Sender<String>,
    pub config_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub db_path: PathBuf,
    pub http: reqwest::Client,
    pub spotify_token: Mutex<Option<(String, i64)>>,
    pub local_player: crate::sources::local_player::LocalPlayer,
}

impl AppState {
    pub fn create(app: &AppHandle) -> Result<Self> {
        let config_dir = app.path().app_config_dir()?;
        let cache_dir = app.path().app_cache_dir()?.join("artwork");
        let data_dir = app.path().app_data_dir()?;
        std::fs::create_dir_all(&config_dir)?;
        std::fs::create_dir_all(&cache_dir)?;
        std::fs::create_dir_all(&data_dir)?;
        let db_path = data_dir.join("noxglow.db");
        crate::playlists::store::init(&db_path)?;
        crate::playlists::smart::init(&db_path)?;
        crate::lyrics::cache::init(&db_path)?;
        let settings = crate::settings::load(&config_dir)?;
        let local_player = crate::sources::local_player::LocalPlayer::start();
        local_player.set_effects(&settings.effects);
        let (bridge_tx, _) = tokio::sync::broadcast::channel(32);
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(std::time::Duration::from_secs(12))
            .build()?;
        Ok(Self {
            now_playing: RwLock::new(NowPlaying::default()),
            palette: RwLock::new(None),
            settings: RwLock::new(settings),
            cancel_song: Mutex::new(None),
            analysis_cancel: Mutex::new(None),
            library_watcher: Mutex::new(None),
            sleep_timer: Mutex::new(None),
            generation: AtomicU64::new(0),
            browser_active_until: AtomicI64::new(0),
            local_active: AtomicBool::new(false),
            last_beat: Mutex::new(BeatFrame::default()),
            queue: Mutex::new(crate::queue::Queue::default()),
            queue_hold_until: AtomicI64::new(0),
            prefetched: Mutex::new(None),
            bridge_tx,
            config_dir,
            cache_dir,
            db_path,
            http,
            spotify_token: Mutex::new(None),
            local_player,
        })
    }

    pub fn now_playing(&self) -> NowPlaying {
        self.now_playing
            .read()
            .map(|value| value.clone())
            .unwrap_or_default()
    }

    pub fn is_playing(&self) -> bool {
        self.now_playing
            .read()
            .map(|value| value.is_playing)
            .unwrap_or(false)
    }

    pub fn settings(&self) -> Settings {
        self.settings
            .read()
            .map(|value| value.clone())
            .unwrap_or_default()
    }

    pub fn palette(&self) -> Option<Palette> {
        self.palette
            .read()
            .map(|value| value.clone())
            .unwrap_or_default()
    }

    pub fn begin_song(&self) -> (u64, CancellationToken) {
        if let Ok(mut slot) = self.analysis_cancel.lock() {
            if let Some(previous) = slot.take() {
                previous.cancel();
            }
        }
        let token = swap_cancel_token(&self.cancel_song);
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        (generation, token)
    }

    pub fn generation_now(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    pub fn is_current(&self, generation: u64) -> bool {
        self.generation.load(Ordering::SeqCst) == generation
    }

    pub fn mark_browser_active(&self) {
        self.browser_active_until
            .store(now_ms() + 4_000, Ordering::SeqCst);
    }

    pub fn browser_is_active(&self) -> bool {
        if self.browser_active_until.load(Ordering::SeqCst) > now_ms() {
            return true;
        }
        let from_browser = self.now_playing().track.is_some_and(|track| {
            matches!(
                track.source,
                crate::contract::SourceId::Ytmusic
                    | crate::contract::SourceId::Soundcloud
                    | crate::contract::SourceId::SpotifyWeb
                    | crate::contract::SourceId::Amazon
            )
        });
        from_browser && crate::media::browser_bridge::is_connected()
    }

    pub fn db(&self) -> Result<rusqlite::Connection> {
        let connection = rusqlite::Connection::open(&self.db_path)?;
        connection.busy_timeout(std::time::Duration::from_secs(3))?;
        connection.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        Ok(connection)
    }
}

pub fn swap_cancel_token(slot: &Mutex<Option<CancellationToken>>) -> CancellationToken {
    match slot.lock() {
        Ok(mut guard) => {
            if let Some(previous) = guard.take() {
                previous.cancel();
            }
            let next = CancellationToken::new();
            *guard = Some(next.clone());
            next
        }
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            if let Some(previous) = guard.take() {
                previous.cancel();
            }
            let next = CancellationToken::new();
            *guard = Some(next.clone());
            next
        }
    }
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_millis() as i64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_token_cancels_the_previous_one() {
        let slot: Mutex<Option<CancellationToken>> = Mutex::new(None);
        let first = swap_cancel_token(&slot);
        assert!(!first.is_cancelled());
        let second = swap_cancel_token(&slot);
        assert!(first.is_cancelled());
        assert!(!second.is_cancelled());
    }

    #[test]
    fn a_poisoned_slot_still_hands_a_token() {
        let slot: Mutex<Option<CancellationToken>> = Mutex::new(None);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = slot.lock().expect("lock");
            panic!("poison");
        }));
        let token = swap_cancel_token(&slot);
        assert!(!token.is_cancelled());
    }
}
