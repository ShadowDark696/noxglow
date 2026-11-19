use crate::contract::Settings;
use crate::error::Result;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn settings_path(config_dir: &Path) -> PathBuf {
    config_dir.join("settings.json")
}

pub fn load(config_dir: &Path) -> Result<Settings> {
    let path = settings_path(config_dir);
    if !path.exists() {
        let defaults = Settings::default();
        save(config_dir, &defaults)?;
        return Ok(defaults);
    }
    let raw = std::fs::read_to_string(&path)?;
    let value: Value = serde_json::from_str(&raw)?;
    let mut base = serde_json::to_value(Settings::default())?;
    merge(&mut base, &value);
    Ok(serde_json::from_value(base)?)
}

pub fn save(config_dir: &Path, settings: &Settings) -> Result<()> {
    let path = settings_path(config_dir);
    let temporary = path.with_extension("json.tmp");
    let serialized = serde_json::to_string_pretty(settings)?;
    std::fs::write(&temporary, serialized)?;
    std::fs::rename(&temporary, &path)?;
    Ok(())
}

pub fn apply_patch(settings: &mut Settings, patch: Value) -> Result<()> {
    let mut base = serde_json::to_value(&*settings)?;
    merge(&mut base, &patch);
    *settings = serde_json::from_value(base)?;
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
    fn patch_keeps_untouched_fields() {
        let mut settings = Settings::default();
        let patch = serde_json::json!({ "clock": { "format24h": false } });
        apply_patch(&mut settings, patch).unwrap();
        assert!(!settings.clock.format24h);
        assert!(settings.clock.enabled);
        assert_eq!(settings.edge.thickness, 6.0);
    }

    #[test]
    fn merge_replaces_arrays() {
        let mut base = serde_json::json!({ "colors": ["a", "b"] });
        let patch = serde_json::json!({ "colors": ["c"] });
        merge(&mut base, &patch);
        assert_eq!(base["colors"], serde_json::json!(["c"]));
    }
}
