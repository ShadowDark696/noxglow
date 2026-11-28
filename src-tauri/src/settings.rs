use crate::contract::{Settings, SETTINGS_VERSION};
use crate::error::Result;
use serde_json::Value;
use std::path::{Path, PathBuf};

const BACKUP_NAME: &str = "settings.bak";

pub fn load(config_dir: &Path) -> Result<Settings> {
    let path = settings_path(config_dir);
    if !path.exists() {
        return reset(config_dir);
    }
    let Ok(raw) = std::fs::read_to_string(&path) else {
        return reset(config_dir);
    };
    let Ok(mut value) = serde_json::from_str::<Value>(raw.trim_start_matches('\u{feff}')) else {
        return reset(config_dir);
    };
    let stored = stored_version(&value);
    if stored > SETTINGS_VERSION {
        return reset(config_dir);
    }
    migrate(&mut value, stored);
    let mut base = serde_json::to_value(Settings::default())?;
    merge(&mut base, &value);
    match serde_json::from_value::<Settings>(base) {
        Ok(mut settings) => {
            settings.version = SETTINGS_VERSION;
            if stash_secrets(&mut settings) {
                save(config_dir, &settings)?;
            }
            Ok(settings)
        }
        Err(_) => reset(config_dir),
    }
}

fn stored_version(value: &Value) -> u32 {
    value
        .get("version")
        .and_then(Value::as_u64)
        .map(|version| version as u32)
        .unwrap_or(1)
}

pub fn migrate(value: &mut Value, from: u32) {
    for version in from..SETTINGS_VERSION {
        if version == 1 {
            migration_one(value);
        }
    }
    if let Value::Object(map) = value {
        map.insert("version".into(), Value::from(SETTINGS_VERSION));
    }
}

fn take(map: &mut serde_json::Map<String, Value>, key: &str) -> Option<Value> {
    map.remove(key)
}

fn migration_one(value: &mut Value) {
    let Value::Object(map) = value else {
        return;
    };
    if let Some(video) = take(map, "wallpaperVideo") {
        let wallpaper = map
            .entry("wallpaper")
            .or_insert_with(|| Value::Object(Default::default()));
        if let Value::Object(wallpaper) = wallpaper {
            wallpaper.entry("customVideo").or_insert(Value::Null);
            if video.is_string() {
                wallpaper.insert("customVideo".into(), video);
            }
        }
    }
    if let Some(blur) = take(map, "glassBlur") {
        let glass = map
            .entry("glass")
            .or_insert_with(|| Value::Object(Default::default()));
        if let Value::Object(glass) = glass {
            glass.entry("blur").or_insert(blur);
        }
    }
}

fn reset(config_dir: &Path) -> Result<Settings> {
    let path = settings_path(config_dir);
    if path.exists() {
        let _ = std::fs::rename(&path, config_dir.join(BACKUP_NAME));
    }
    let mut defaults = Settings::default();
    if other_wallpaper_running() {
        defaults.wallpaper.enabled = false;
        tracing::info!("another live wallpaper app is running, the wallpaper starts off");
    }
    save(config_dir, &defaults)?;
    Ok(defaults)
}

#[cfg(windows)]
fn other_wallpaper_running() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("tasklist")
        .args(["/FO", "CSV", "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|output| lists_wallpaper_engine(&String::from_utf8_lossy(&output.stdout)))
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn other_wallpaper_running() -> bool {
    false
}

#[cfg(any(windows, test))]
fn lists_wallpaper_engine(tasks: &str) -> bool {
    let lowered = tasks.to_lowercase();
    lowered.contains("\"wallpaper32.exe\"") || lowered.contains("\"wallpaper64.exe\"")
}

fn stash_secrets(settings: &mut Settings) -> bool {
    let key = std::mem::take(&mut settings.translation.api_key);
    if key.trim().is_empty() {
        return false;
    }
    let _ = crate::integrations::keys::update(|keys| keys.translation_key = key.trim().to_string());
    true
}

pub fn save(config_dir: &Path, settings: &Settings) -> Result<()> {
    let path = settings_path(config_dir);
    let temporary = path.with_extension("json.tmp");
    let mut clean = settings.clone();
    stash_secrets(&mut clean);
    let mut value = serde_json::to_value(&clean)?;
    if let Value::Object(map) = &mut value {
        map.insert("version".into(), Value::from(SETTINGS_VERSION));
    }
    let serialized = serde_json::to_string_pretty(&value)?;
    std::fs::write(&temporary, serialized)?;
    std::fs::rename(&temporary, &path)?;
    Ok(())
}

fn settings_path(config_dir: &Path) -> PathBuf {
    config_dir.join("settings.json")
}

pub fn apply_patch(settings: &mut Settings, patch: Value) -> Result<()> {
    let mut base = serde_json::to_value(&*settings)?;
    merge(&mut base, &patch);
    *settings = serde_json::from_value(base)?;
    settings.version = SETTINGS_VERSION;
    Ok(())
}

fn merge(base: &mut Value, patch: &Value) {
    match (base, patch) {
        (Value::Object(base_map), Value::Object(patch_map)) => {
            for (key, value) in patch_map {
                match base_map.get_mut(key) {
                    Some(existing) => merge(existing, value),
                    None => {
                        base_map.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (base_slot, patch_value) => {
            *base_slot = patch_value.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_wallpaper_engine_in_the_task_list() {
        assert!(lists_wallpaper_engine(
            "\"wallpaper64.exe\",\"1234\",\"Console\""
        ));
        assert!(!lists_wallpaper_engine("\"noxglow.exe\",\"1\""));
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "noxglow-settings-{name}-{}",
            uuid::Uuid::new_v4().simple()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn patch_keeps_untouched_fields() {
        let mut settings = Settings::default();
        let patch = serde_json::json!({ "clock": { "format24h": false } });
        apply_patch(&mut settings, patch).unwrap();
        assert!(!settings.clock.format24h);
        assert!(settings.clock.enabled);
        assert_eq!(settings.edge.thickness, 24.0);
    }

    #[test]
    fn broken_settings_are_backed_up() {
        let dir = temp_dir("broken");
        std::fs::write(dir.join("settings.json"), "\u{feff}not json").unwrap();
        let settings = load(&dir).unwrap();
        assert!(settings.edge.enabled);
        assert_eq!(settings.version, SETTINGS_VERSION);
        assert!(dir.join(BACKUP_NAME).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn version_is_written_on_save() {
        let dir = temp_dir("save");
        save(&dir, &Settings::default()).unwrap();
        let raw = std::fs::read_to_string(dir.join("settings.json")).unwrap();
        let value: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["version"], Value::from(SETTINGS_VERSION));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn migration_one_moves_legacy_keys() {
        let mut value = serde_json::json!({
            "wallpaperVideo": "C:/videos/fondo.mp4",
            "glassBlur": 12.0
        });
        migrate(&mut value, 1);
        assert_eq!(value["wallpaper"]["customVideo"], "C:/videos/fondo.mp4");
        assert_eq!(value["glass"]["blur"], 12.0);
        assert!(value.get("wallpaperVideo").is_none());
        assert_eq!(value["version"], Value::from(SETTINGS_VERSION));
    }

    #[test]
    fn migration_one_keeps_newer_keys() {
        let mut value = serde_json::json!({ "glass": { "blur": 3.0 }, "glassBlur": 9.0 });
        migrate(&mut value, 1);
        assert_eq!(value["glass"]["blur"], 3.0);
    }

    #[test]
    fn migrated_file_loads_with_defaults_filled() {
        let dir = temp_dir("migrate");
        let raw = serde_json::json!({ "wallpaperVideo": null, "clock": { "font": "bebas" } });
        std::fs::write(dir.join("settings.json"), raw.to_string()).unwrap();
        let settings = load(&dir).unwrap();
        assert_eq!(settings.version, SETTINGS_VERSION);
        assert!(settings.edge.enabled);
        assert_eq!(settings.clock.font, "bebas");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn future_version_falls_back_to_defaults() {
        let dir = temp_dir("future");
        std::fs::write(
            dir.join("settings.json"),
            serde_json::json!({ "version": SETTINGS_VERSION + 3 }).to_string(),
        )
        .unwrap();
        let settings = load(&dir).unwrap();
        assert_eq!(settings.version, SETTINGS_VERSION);
        assert!(dir.join(BACKUP_NAME).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn merge_replaces_arrays() {
        let mut base = serde_json::json!({ "colors": ["a", "b"] });
        let patch = serde_json::json!({ "colors": ["c"] });
        merge(&mut base, &patch);
        assert_eq!(base["colors"], serde_json::json!(["c"]));
    }
}
