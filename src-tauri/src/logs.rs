use log::LevelFilter;
use std::path::PathBuf;
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt};
use tracing_subscriber::{fmt, EnvFilter};

const IDENTIFIER: &str = "app.noxglow.desktop";
const ENV_LEVEL: &str = "NOXGLOW_LOG";
const MAX_FILE_BYTES: u128 = 5 * 1024 * 1024;
const KEPT_FILES: usize = 5;

pub fn dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Logs"));
    #[cfg(all(unix, not(target_os = "macos")))]
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")));
    base.map(|path| path.join(IDENTIFIER).join("logs"))
}

fn parse_level(raw: &str) -> Option<LevelFilter> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "off" => Some(LevelFilter::Off),
        "error" => Some(LevelFilter::Error),
        "warn" => Some(LevelFilter::Warn),
        "info" => Some(LevelFilter::Info),
        "debug" => Some(LevelFilter::Debug),
        "trace" => Some(LevelFilter::Trace),
        _ => None,
    }
}

pub fn level() -> LevelFilter {
    std::env::var(ENV_LEVEL)
        .ok()
        .and_then(|value| parse_level(&value))
        .unwrap_or(LevelFilter::Info)
}

fn env_filter() -> EnvFilter {
    let configured = std::env::var(ENV_LEVEL)
        .ok()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty());
    match configured {
        Some(level) => EnvFilter::new(format!("noxglow={level},warn")),
        None => EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("noxglow=info,warn")),
    }
}

struct FieldCollector {
    message: String,
}

impl Visit for FieldCollector {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if !self.message.is_empty() {
            self.message.push(' ');
        }
        if field.name() == "message" {
            self.message.push_str(&format!("{value:?}"));
        } else {
            self.message.push_str(field.name());
            self.message.push('=');
            self.message.push_str(&format!("{value:?}"));
        }
    }
}

struct LogBridge;

impl<S: Subscriber> Layer<S> for LogBridge {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let mut collector = FieldCollector {
            message: String::new(),
        };
        event.record(&mut collector);
        let level = match *event.metadata().level() {
            Level::ERROR => log::Level::Error,
            Level::WARN => log::Level::Warn,
            Level::INFO => log::Level::Info,
            Level::DEBUG => log::Level::Debug,
            Level::TRACE => log::Level::Trace,
        };
        log::log!(
            target: event.metadata().target(),
            level,
            "{}",
            collector.message
        );
    }
}

pub fn plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri_plugin_log::Builder::new()
        .clear_targets()
        .target(tauri_plugin_log::Target::new(
            tauri_plugin_log::TargetKind::LogDir {
                file_name: Some("noxglow".into()),
            },
        ))
        .level(level())
        .max_file_size(MAX_FILE_BYTES)
        .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(KEPT_FILES))
        .build()
}

pub fn init() {
    let subscriber = tracing_subscriber::registry()
        .with(env_filter())
        .with(fmt::layer())
        .with(LogBridge);
    let _ = tracing::subscriber::set_global_default(subscriber);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_names_parse() {
        assert_eq!(parse_level("warn"), Some(LevelFilter::Warn));
        assert_eq!(parse_level(" DEBUG "), Some(LevelFilter::Debug));
        assert_eq!(parse_level("off"), Some(LevelFilter::Off));
    }

    #[test]
    fn unknown_level_is_ignored() {
        assert_eq!(parse_level("loud"), None);
    }

    #[test]
    fn log_dir_ends_with_logs() {
        if let Some(path) = dir() {
            assert!(path.ends_with("logs"));
        }
    }
}
