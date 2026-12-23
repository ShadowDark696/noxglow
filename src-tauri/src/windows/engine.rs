use crate::contract::WallpaperSettings;
use std::sync::atomic::{AtomicBool, Ordering};

static RUNNING: AtomicBool = AtomicBool::new(false);

pub fn refresh() -> bool {
    let running = scan();
    RUNNING.store(running, Ordering::Relaxed);
    running
}

pub fn is_running() -> bool {
    RUNNING.load(Ordering::Relaxed)
}

pub fn shows_ours(settings: &WallpaperSettings) -> bool {
    is_ours(settings, is_running())
}

fn is_ours(settings: &WallpaperSettings, engine: bool) -> bool {
    settings.enabled && !(engine && settings.yield_to_wallpaper_engine)
}

#[cfg(any(windows, test))]
fn is_engine(process: &str) -> bool {
    ["wallpaper32.exe", "wallpaper64.exe"]
        .iter()
        .any(|name| process.eq_ignore_ascii_case(name))
}

#[cfg(windows)]
pub fn scan() -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return false;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut has_more = Process32FirstW(snapshot, &mut entry).is_ok();
        let mut is_found = false;
        while has_more && !is_found {
            let name = entry.szExeFile;
            let length = name
                .iter()
                .position(|unit| *unit == 0)
                .unwrap_or(name.len());
            is_found = is_engine(&String::from_utf16_lossy(&name[..length]));
            has_more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
        is_found
    }
}

#[cfg(not(windows))]
pub fn scan() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::Settings;

    fn wallpaper(enabled: bool, yields: bool) -> WallpaperSettings {
        WallpaperSettings {
            enabled,
            yield_to_wallpaper_engine: yields,
            ..Settings::default().wallpaper
        }
    }

    #[test]
    fn spots_wallpaper_engine_but_not_its_service() {
        assert!(is_engine("wallpaper64.exe"));
        assert!(is_engine("Wallpaper32.exe"));
        assert!(!is_engine("wallpaperservice32.exe"));
        assert!(!is_engine("noxglow.exe"));
    }

    #[test]
    fn steps_aside_only_while_wallpaper_engine_runs() {
        assert!(!is_ours(&wallpaper(true, true), true));
        assert!(is_ours(&wallpaper(true, true), false));
    }

    #[test]
    fn stays_when_told_not_to_yield() {
        assert!(is_ours(&wallpaper(true, false), true));
    }

    #[test]
    fn a_wallpaper_turned_off_never_shows() {
        assert!(!is_ours(&wallpaper(false, true), false));
        assert!(!is_ours(&wallpaper(false, false), true));
    }
}
