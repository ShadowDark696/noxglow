use crate::contract::PowerState;
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let mut last: Option<PowerState> = None;
        let mut interval = tokio::time::interval(Duration::from_millis(2000));
        loop {
            interval.tick().await;
            let current = snapshot();
            if last == Some(current) {
                continue;
            }
            last = Some(current);
            tracing::debug!(
                on_battery = current.on_battery,
                fullscreen = current.fullscreen_app,
                "power state change"
            );
            events::emit(&app, Event::Power(current));
            apply(&app, current);
        }
    });
}

fn apply(app: &AppHandle, state: PowerState) {
    let settings = app.state::<Arc<AppState>>().settings();
    if settings.performance.hide_on_fullscreen {
        if state.fullscreen_app {
            crate::windows::edge::hide_all(app);
        } else {
            let _ = crate::windows::edge::sync(app);
        }
        if let Some(window) = app.get_webview_window(crate::windows::desktop::LABEL) {
            if state.fullscreen_app {
                let _ = window.hide();
            } else {
                let _ = window.show();
            }
        }
        if let Some(window) = app.get_webview_window(crate::windows::wallpaper::LABEL) {
            if state.fullscreen_app {
                let _ = window.hide();
            } else {
                let _ = window.show();
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn snapshot() -> PowerState {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect};

    unsafe {
        let mut status = SYSTEM_POWER_STATUS::default();
        let on_battery = GetSystemPowerStatus(&mut status).is_ok() && status.ACLineStatus == 0;
        let foreground = GetForegroundWindow();
        let mut fullscreen = false;
        if !foreground.0.is_null() {
            let mut rect = RECT::default();
            if GetWindowRect(foreground, &mut rect).is_ok() {
                let monitor = MonitorFromWindow(foreground, MONITOR_DEFAULTTONEAREST);
                let mut info = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(monitor, &mut info).as_bool() {
                    let bounds = info.rcMonitor;
                    fullscreen = rect.left <= bounds.left
                        && rect.top <= bounds.top
                        && rect.right >= bounds.right
                        && rect.bottom >= bounds.bottom;
                }
            }
        }
        PowerState {
            on_battery,
            fullscreen_app: fullscreen,
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn snapshot() -> PowerState {
    PowerState::default()
}
