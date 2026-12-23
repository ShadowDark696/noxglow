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
    let has_yielded = start_yielding(&mut value, crate::windows::engine::scan());
    let mut base = serde_json::to_value(Settings::default())?;
    merge(&mut base, &value);
    match serde_json::from_value::<Settings>(base) {
        Ok(mut settings) => {
            settings.version = SETTINGS_VERSION;
            if stash_secrets(&mut settings) || has_yielded {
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
    let defaults = Settings::default();
    save(config_dir, &defaults)?;
    Ok(defaults)
}

fn start_yielding(value: &mut Value, engine: bool) -> bool {
    let Some(Value::Object(wallpaper)) = value.get_mut("wallpaper") else {
        return false;
    };
    let was_turned_off = wallpaper.get("enabled") == Some(&Value::Bool(false));
    if !engine || !was_turned_off || wallpaper.contains_key("yieldToWallpaperEngine") {
        return false;
    }
    wallpaper.insert("enabled".into(), Value::Bool(true));
    wallpaper.insert("yieldToWallpaperEngine".into(), Value::Bool(true));
    true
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
    fn a_wallpaper_turned_off_for_wallpaper_engine_now_yields() {
        let mut value = serde_json::json!({ "wallpaper": { "enabled": false } });
        assert!(start_yielding(&mut value, true));
        assert_eq!(value["wallpaper"]["enabled"], true);
        assert_eq!(value["wallpaper"]["yieldToWallpaperEngine"], true);
        value["wallpaper"]["enabled"] = Value::Bool(false);
        assert!(!start_yielding(&mut value, true));
        assert_eq!(value["wallpaper"]["enabled"], false);
    }

    #[test]
    fn a_wallpaper_turned_off_without_wallpaper_engine_stays_off() {
        let mut value = serde_json::json!({ "wallpaper": { "enabled": false } });
        assert!(!start_yielding(&mut value, false));
        assert_eq!(value["wallpaper"]["enabled"], false);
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
    fn a_missing_file_starts_from_the_defaults() {
        let dir = temp_dir("missing");
        let settings = load(&dir).unwrap();
        assert!(settings.edge.enabled);
        assert_eq!(settings.wallpaper.home, "ember");
        assert_eq!(settings.version, SETTINGS_VERSION);
        assert!(dir.join("settings.json").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn saved_settings_come_back() {
        let dir = temp_dir("round");
        let mut settings = Settings::default();
        settings.clock.format24h = false;
        settings.edge.thickness = 33.0;
        save(&dir, &settings).unwrap();
        let loaded = load(&dir).unwrap();
        assert!(!loaded.clock.format24h);
        assert_eq!(loaded.edge.thickness, 33.0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn saving_leaves_no_temporary_file() {
        let dir = temp_dir("temporary");
        save(&dir, &Settings::default()).unwrap();
        assert!(dir.join("settings.json").exists());
        assert!(!dir.join("settings.json.tmp").exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_unknown_group_is_ignored() {
        let dir = temp_dir("unknown");
        let raw = serde_json::json!({
            "version": SETTINGS_VERSION,
            "mystery": { "a": 1 },
            "clock": { "font": "oswald" }
        });
        std::fs::write(dir.join("settings.json"), raw.to_string()).unwrap();
        let settings = load(&dir).unwrap();
        assert_eq!(settings.clock.font, "oswald");
        assert!(!dir.join(BACKUP_NAME).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_without_a_version_is_migrated_from_the_first_one() {
        let dir = temp_dir("no-version");
        let raw = serde_json::json!({ "wallpaperVideo": "C:/videos/fondo.mp4" });
        std::fs::write(dir.join("settings.json"), raw.to_string()).unwrap();
        let settings = load(&dir).unwrap();
        assert_eq!(
            settings.wallpaper.custom_video.as_deref(),
            Some("C:/videos/fondo.mp4")
        );
        assert_eq!(settings.version, SETTINGS_VERSION);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_null_version_counts_as_the_first_one() {
        let dir = temp_dir("null-version");
        let raw = serde_json::json!({ "version": null, "glassBlur": 12.0 });
        std::fs::write(dir.join("settings.json"), raw.to_string()).unwrap();
        let settings = load(&dir).unwrap();
        assert_eq!(settings.glass.blur, 12.0);
        assert_eq!(settings.version, SETTINGS_VERSION);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_version_that_is_not_a_number_counts_as_the_first_one() {
        let dir = temp_dir("text-version");
        let raw = serde_json::json!({ "version": "dos", "glassBlur": 5.0 });
        std::fs::write(dir.join("settings.json"), raw.to_string()).unwrap();
        let settings = load(&dir).unwrap();
        assert_eq!(settings.glass.blur, 5.0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn migrating_an_up_to_date_file_changes_nothing() {
        let mut value = serde_json::json!({
            "version": SETTINGS_VERSION,
            "clock": { "font": "bebas" }
        });
        let before = value.clone();
        migrate(&mut value, SETTINGS_VERSION);
        assert_eq!(value, before);
    }

    #[test]
    fn a_bom_and_a_trailing_newline_are_tolerated() {
        let dir = temp_dir("bom");
        let raw = format!(
            "\u{feff}{}\n",
            serde_json::json!({ "version": SETTINGS_VERSION, "clock": { "font": "bebas" } })
        );
        std::fs::write(dir.join("settings.json"), raw).unwrap();
        let settings = load(&dir).unwrap();
        assert_eq!(settings.clock.font, "bebas");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_patch_with_an_unknown_key_is_ignored() {
        let mut settings = Settings::default();
        let patch = serde_json::json!({ "mystery": 3, "clock": { "font": "oswald" } });
        apply_patch(&mut settings, patch).unwrap();
        assert_eq!(settings.clock.font, "oswald");
    }

    #[test]
    fn a_patch_with_the_wrong_type_is_refused() {
        let mut settings = Settings::default();
        let patch = serde_json::json!({ "clock": { "format24h": "yes" } });
        assert!(apply_patch(&mut settings, patch).is_err());
        assert!(settings.clock.format24h);
    }

    #[test]
    fn merge_replaces_arrays() {
        let mut base = serde_json::json!({ "colors": ["a", "b"] });
        let patch = serde_json::json!({ "colors": ["c"] });
        merge(&mut base, &patch);
        assert_eq!(base["colors"], serde_json::json!(["c"]));
    }
}
