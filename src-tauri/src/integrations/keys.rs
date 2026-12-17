use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

const SERVICE: &str = "app.noxglow.desktop";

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
    pub translation_key: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
struct Stored {
    lastfm_user: String,
    listenbrainz_user: String,
}

static PATH: OnceLock<PathBuf> = OnceLock::new();
static KEYS: RwLock<Option<Keys>> = RwLock::new(None);

fn entry(field: &str) -> Option<keyring::Entry> {
    match keyring::Entry::new(SERVICE, field) {
        Ok(entry) => Some(entry),
        Err(error) => {
            tracing::warn!(%error, field, "keyring entry unavailable");
            None
        }
    }
}

fn read_secret(field: &str) -> String {
    let Some(entry) = entry(field) else {
        return String::new();
    };
    match entry.get_password() {
        Ok(value) => value,
        Err(keyring::Error::NoEntry) => String::new(),
        Err(error) => {
            tracing::warn!(%error, field, "keyring read failed");
            String::new()
        }
    }
}

fn write_secret(field: &str, value: &str) {
    let Some(entry) = entry(field) else {
        return;
    };
    if value.is_empty() {
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => {}
            Err(error) => tracing::warn!(%error, field, "keyring delete failed"),
        }
        return;
    }
    if let Err(error) = entry.set_password(value) {
        tracing::warn!(%error, field, "keyring write failed");
    }
}

fn secrets(keys: &Keys) -> [(&'static str, &str); 6] {
    [
        ("lastfm_key", &keys.lastfm_key),
        ("lastfm_secret", &keys.lastfm_secret),
        ("lastfm_session", &keys.lastfm_session),
        ("listenbrainz_token", &keys.listenbrainz_token),
        ("discord_app_id", &keys.discord_app_id),
        ("translation_key", &keys.translation_key),
    ]
}

fn secret_updates<'a>(previous: &Keys, next: &'a Keys) -> Vec<(&'static str, &'a str)> {
    let mut changes = Vec::new();
    for ((name, before), (_, after)) in secrets(previous).into_iter().zip(secrets(next)) {
        if before != after {
            changes.push((name, after));
        }
    }
    changes
}

fn write_names(path: &PathBuf, keys: &Keys) -> crate::error::Result<()> {
    let stored = Stored {
        lastfm_user: keys.lastfm_user.clone(),
        listenbrainz_user: keys.listenbrainz_user.clone(),
    };
    let current = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Stored>(&text).ok());
    if current.as_ref() == Some(&stored) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec_pretty(&stored)?)?;
    std::fs::rename(temporary, path)?;
    Ok(())
}

pub fn load(path: PathBuf) {
    let legacy = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Keys>(&text).ok())
        .unwrap_or_default();
    let mut keys = Keys::default();
    for (name, value) in secrets(&legacy) {
        if value.trim().is_empty() {
            continue;
        }
        write_secret(name, value);
    }
    keys.lastfm_user = prefer(read_secret("lastfm_user"), legacy.lastfm_user.clone());
    keys.lastfm_key = prefer(read_secret("lastfm_key"), legacy.lastfm_key.clone());
    keys.lastfm_secret = prefer(read_secret("lastfm_secret"), legacy.lastfm_secret.clone());
    keys.lastfm_session = prefer(read_secret("lastfm_session"), legacy.lastfm_session.clone());
    keys.listenbrainz_token = prefer(
        read_secret("listenbrainz_token"),
        legacy.listenbrainz_token.clone(),
    );
    keys.listenbrainz_user = prefer(
        read_secret("listenbrainz_user"),
        legacy.listenbrainz_user.clone(),
    );
    keys.discord_app_id = prefer(read_secret("discord_app_id"), legacy.discord_app_id.clone());
    keys.translation_key = read_secret("translation_key");
    if !legacy.lastfm_key.is_empty() || !legacy.listenbrainz_token.is_empty() {
        tracing::info!("integration secrets moved to the system keyring");
    }
    let _ = write_names(&path, &keys);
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
    let previous = get();
    let mut keys = previous.clone();
    change(&mut keys);
    for (name, value) in secret_updates(&previous, &keys) {
        write_secret(name, value);
    }
    if let Some(path) = PATH.get() {
        write_names(path, &keys)?;
    }
    if let Ok(mut slot) = KEYS.write() {
        *slot = Some(keys);
    }
    Ok(())
}

fn prefer(primary: String, fallback: String) -> String {
    if primary.trim().is_empty() {
        fallback
    } else {
        primary
    }
}

pub fn spotify_token() -> String {
    read_secret("spotify_refresh_token").trim().to_string()
}

pub fn save_spotify_token(token: &str) {
    write_secret("spotify_refresh_token", token.trim());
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

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(lastfm: &str, token: &str) -> Keys {
        Keys {
            lastfm_key: lastfm.into(),
            listenbrainz_token: token.into(),
            ..Keys::default()
        }
    }

    #[test]
    fn unchanged_secrets_are_not_written_again() {
        let before = keys("abc", "token");
        assert!(secret_updates(&before, &before).is_empty());
    }

    #[test]
    fn a_new_token_is_queued_once() {
        let before = keys("abc", "");
        let after = keys("abc", "fresh");
        let changes = secret_updates(&before, &after);
        assert_eq!(changes, vec![("listenbrainz_token", "fresh")]);
    }

    #[test]
    fn clearing_a_secret_sends_an_empty_value() {
        let before = keys("abc", "token");
        let after = keys("", "token");
        assert_eq!(secret_updates(&before, &after), vec![("lastfm_key", "")]);
    }

    #[test]
    fn the_names_file_never_holds_secrets() {
        let dir = std::env::temp_dir().join(format!("noxglow-keys-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("integrations.json");
        let mut full = keys("super-secret", "super-token");
        full.lastfm_user = "someone".into();
        write_names(&path, &full).expect("write names");
        let text = std::fs::read_to_string(&path).expect("read back");
        assert!(!text.contains("super-secret"));
        assert!(!text.contains("super-token"));
        assert!(text.contains("someone"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn empty_saved_key_falls_back_to_the_environment() {
        assert_eq!(pick(" saved ", "NOXGLOW_TEST_KEY"), Some("saved".into()));
        assert_eq!(pick("   ", "NOXGLOW_TEST_KEY_MISSING"), None);
    }

    #[test]
    fn prefer_keeps_the_first_non_empty_value() {
        assert_eq!(prefer(String::new(), "legacy".into()), "legacy");
        assert_eq!(prefer("keyring".into(), "legacy".into()), "keyring");
    }
}
