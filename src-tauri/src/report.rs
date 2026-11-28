use std::path::{Path, PathBuf};

const REPORT_PREFIX: &str = "crash-";

fn home_hints() -> Vec<String> {
    ["USERPROFILE", "HOME"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .filter(|value| value.len() > 3)
        .collect()
}

fn scrub(text: &str, hints: &[String]) -> String {
    let mut output = text.to_string();
    for hint in hints {
        output = output.replace(hint.as_str(), "<home>");
        output = output.replace(hint.replace('\\', "/").as_str(), "<home>");
    }
    output
}

fn os_name() -> String {
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}

pub fn build(
    version: &str,
    thread: &str,
    location: &str,
    message: &str,
    backtrace: &str,
    hints: &[String],
) -> String {
    let text = format!(
        "noxglow {version}\nplatform: {}\nthread: {thread}\nlocation: {location}\nmessage: {message}\n\n{backtrace}\n",
        os_name()
    );
    scrub(&text, hints)
}

pub fn write_report(directory: &Path, stamp: u128, content: &str) -> Option<PathBuf> {
    std::fs::create_dir_all(directory).ok()?;
    let path = directory.join(format!("{REPORT_PREFIX}{stamp}.txt"));
    std::fs::write(&path, content).ok()?;
    Some(path)
}

pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|value| value.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".into());
        let location = info
            .location()
            .map(|location| format!("{}:{}", location.file(), location.line()))
            .unwrap_or_else(|| "unknown".into());
        let thread = std::thread::current()
            .name()
            .unwrap_or("unnamed")
            .to_string();
        let backtrace = std::backtrace::Backtrace::force_capture().to_string();
        let content = build(
            env!("CARGO_PKG_VERSION"),
            &thread,
            &location,
            &message,
            &backtrace,
            &home_hints(),
        );
        if let Some(directory) = crate::logs::dir() {
            write_report(&directory, crate::state::now_ms() as u128, &content);
        }
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_paths_are_scrubbed() {
        let hints = vec!["C:\\Users\\Ana".to_string()];
        let text = "panic at C:\\Users\\Ana\\Music\\song.mp3";
        assert_eq!(scrub(text, &hints), "panic at <home>\\Music\\song.mp3");
    }

    #[test]
    fn forward_slash_home_is_scrubbed() {
        let hints = vec!["C:\\Users\\Ana".to_string()];
        let text = "C:/Users/Ana/Music";
        assert_eq!(scrub(text, &hints), "<home>/Music");
    }

    #[test]
    fn report_mentions_version_and_hides_home() {
        let hints = vec!["C:\\Users\\Ana".to_string()];
        let content = build(
            "9.9.9",
            "main",
            "src/lib.rs:10",
            "boom C:\\Users\\Ana\\x",
            "backtrace C:\\Users\\Ana\\y",
            &hints,
        );
        assert!(content.contains("noxglow 9.9.9"));
        assert!(content.contains("thread: main"));
        assert!(!content.contains("Ana"));
        assert!(content.contains("<home>"));
    }

    #[test]
    fn reports_are_written_with_stable_prefix() {
        let dir =
            std::env::temp_dir().join(format!("noxglow-reports-{}", uuid::Uuid::new_v4().simple()));
        let path = write_report(&dir, 42, "content").expect("report");
        assert!(path.ends_with("crash-42.txt"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "content");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn empty_hints_leave_text_alone() {
        assert_eq!(scrub("plain text", &[]), "plain text");
    }
}
