use crate::contract::PowerState;
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager};

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let mut last: Option<PowerState> = None;
        let mut pending: Option<PowerState> = None;
        let mut interval = tokio::time::interval(Duration::from_millis(2000));
        loop {
            interval.tick().await;
            let current = snapshot();
            if last == Some(current) {
                pending = None;
                continue;
            }
            let entering_fullscreen =
                current.fullscreen_app && !last.map(|value| value.fullscreen_app).unwrap_or(false);
            if entering_fullscreen && pending != Some(current) {
                pending = Some(current);
                continue;
            }
            pending = None;
            last = Some(current);
            tracing::debug!(
                on_battery = current.on_battery,
                fullscreen = current.fullscreen_app,
                "power state change"
            );
            events::emit(&app, Event::Power(current));
            events::on_main(&app, move |main| apply(main, current));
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
                crate::windows::show_passive(&window);
            }
        }
        if let Some(window) = app.get_webview_window(crate::windows::wallpaper::LABEL) {
            if state.fullscreen_app {
                let _ = window.hide();
            } else {
                crate::windows::show_passive(&window);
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
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, GWL_STYLE,
        WS_CAPTION,
    };

    unsafe {
        let mut status = SYSTEM_POWER_STATUS::default();
        let on_battery = GetSystemPowerStatus(&mut status).is_ok() && status.ACLineStatus == 0;
        let foreground = GetForegroundWindow();
        let mut fullscreen = false;
        let mut owner = 0u32;
        if !foreground.0.is_null() {
            GetWindowThreadProcessId(foreground, Some(&mut owner));
        }
        let is_own = owner == GetCurrentProcessId();
        if !foreground.0.is_null() && !is_own && !is_shell_window(foreground) {
            let style = GetWindowLongW(foreground, GWL_STYLE) as u32;
            let has_caption = style & WS_CAPTION.0 == WS_CAPTION.0;
            let mut rect = RECT::default();
            if GetWindowRect(foreground, &mut rect).is_ok() {
                let monitor = MonitorFromWindow(foreground, MONITOR_DEFAULTTONEAREST);
                let mut info = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if GetMonitorInfoW(monitor, &mut info).as_bool() {
                    let bounds = info.rcMonitor;
                    fullscreen = !has_caption
                        && rect.left <= bounds.left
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

#[cfg(target_os = "windows")]
fn is_shell_window(window: windows::Win32::Foundation::HWND) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::GetClassNameW;

    let mut buffer = [0u16; 64];
    let length = unsafe { GetClassNameW(window, &mut buffer) } as usize;
    let class = String::from_utf16_lossy(&buffer[..length]);
    matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd")
}

#[cfg(not(target_os = "windows"))]
fn snapshot() -> PowerState {
    PowerState::default()
}
