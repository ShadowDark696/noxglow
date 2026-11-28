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
        .body("Noxglow está activo y sonando en segundo plano.")
        .show()
    {
        tracing::warn!("startup notification failed: {error}");
    }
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
}
