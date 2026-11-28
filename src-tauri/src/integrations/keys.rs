use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Keys {
    pub lastfm_key: String,
    pub lastfm_secret: String,
    pub lastfm_session: String,
    pub lastfm_user: String,
    pub listenbrainz_token: String,
    pub listenbrainz_user: String,
    pub discord_app_id: String,
}

static PATH: OnceLock<PathBuf> = OnceLock::new();
static KEYS: RwLock<Option<Keys>> = RwLock::new(None);

pub fn load(path: PathBuf) {
    let keys = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Keys>(&text).ok())
        .unwrap_or_default();
    let _ = PATH.set(path);
    if let Ok(mut slot) = KEYS.write() {
        *slot = Some(keys);
    }
}

pub fn get() -> Keys {
    KEYS.read()
        .ok()
        .and_then(|slot| slot.clone())
        .unwrap_or_default()
}

pub fn update(change: impl FnOnce(&mut Keys)) -> crate::error::Result<()> {
    let mut keys = get();
    change(&mut keys);
    if let Some(path) = PATH.get() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, serde_json::to_vec_pretty(&keys)?)?;
    }
    if let Ok(mut slot) = KEYS.write() {
        *slot = Some(keys);
    }
    Ok(())
}

pub fn pick(saved: &str, variable: &str) -> Option<String> {
    let value = if saved.trim().is_empty() {
        std::env::var(variable).unwrap_or_default()
    } else {
        saved.to_string()
    };
    let value = value.trim().to_string();
    (!value.is_empty()).then_some(value)
}
