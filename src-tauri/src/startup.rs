use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

pub const AUTOSTART_FLAG: &str = "--autostart";

pub fn announce(app: &AppHandle) {
    if !launched_by_autostart(std::env::args()) {
        return;
    }
    if let Err(error) = app
        .notification()
        .builder()
        .title("Noxglow")
        .body(ready_text(system_speaks_spanish()))
        .show()
    {
        tracing::warn!("startup notification failed: {error}");
    }
}

fn ready_text(spanish: bool) -> &'static str {
    if spanish {
        "Noxglow está listo en segundo plano."
    } else {
        "Noxglow is ready in the background."
    }
}

#[cfg(windows)]
fn system_speaks_spanish() -> bool {
    use windows::Win32::Globalization::GetUserDefaultUILanguage;
    is_spanish(unsafe { GetUserDefaultUILanguage() })
}

#[cfg(windows)]
fn is_spanish(language: u16) -> bool {
    const PRIMARY_MASK: u16 = 0x3ff;
    const SPANISH: u16 = 0x0a;
    language & PRIMARY_MASK == SPANISH
}

#[cfg(not(windows))]
fn system_speaks_spanish() -> bool {
    std::env::var("LANG").is_ok_and(|lang| lang.starts_with("es"))
}

fn launched_by_autostart(mut args: impl Iterator<Item = String>) -> bool {
    args.any(|arg| arg == AUTOSTART_FLAG)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_autostart_flag_announces() {
        let manual = ["noxglow.exe".to_string()];
        let boot = ["noxglow.exe".to_string(), AUTOSTART_FLAG.to_string()];
        assert!(!launched_by_autostart(manual.into_iter()));
        assert!(launched_by_autostart(boot.into_iter()));
    }

    #[cfg(windows)]
    #[test]
    fn every_spanish_region_counts_as_spanish() {
        assert!(is_spanish(0x0c0a));
        assert!(is_spanish(0x080a));
        assert!(is_spanish(0x240a));
        assert!(!is_spanish(0x0409));
        assert_ne!(ready_text(true), ready_text(false));
    }
}
