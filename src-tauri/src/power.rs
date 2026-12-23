use crate::contract::PowerState;
use crate::events::{self, Event};
use crate::state::AppState;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

const ENGINE_CHECK: Duration = Duration::from_secs(4);

#[derive(Default)]
struct Attention {
    last: Option<PowerState>,
    pending: Option<PowerState>,
}

struct Change {
    state: PowerState,
    windows: bool,
    wallpaper: bool,
}

impl Attention {
    fn step(&mut self, current: PowerState) -> Option<Change> {
        if self.last == Some(current) {
            self.pending = None;
            return None;
        }
        let entering_fullscreen =
            current.fullscreen_app && !self.last.is_some_and(|last| last.fullscreen_app);
        if entering_fullscreen && self.pending != Some(current) {
            self.pending = Some(current);
            return None;
        }
        self.pending = None;
        let windows = self.last.is_none_or(|last| {
            last.fullscreen_app != current.fullscreen_app || last.away != current.away
        });
        let wallpaper = self
            .last
            .is_none_or(|last| last.wallpaper_engine != current.wallpaper_engine);
        self.last = Some(current);
        Some(Change {
            state: current,
            windows,
            wallpaper,
        })
    }
}

pub fn spawn(app: AppHandle) {
    tokio::spawn(async move {
        let mut attention = Attention::default();
        let mut engine_checked = Instant::now();
        loop {
            let idle = {
                let state = app.state::<Arc<AppState>>();
                let now = state.now_playing();
                !now.is_playing && now.track.is_none()
            };
            tokio::time::sleep(if idle {
                Duration::from_secs(5)
            } else {
                Duration::from_secs(1)
            })
            .await;
            if engine_checked.elapsed() >= ENGINE_CHECK {
                engine_checked = Instant::now();
                crate::windows::engine::refresh();
            }
            let mut current = snapshot();
            current.wallpaper_engine = crate::windows::engine::is_running();
            if !current.away {
                current.away = rest_after_idle(&app)
                    .is_some_and(|millis| idle_millis().is_some_and(|idle| idle >= millis));
            }
            let Some(change) = attention.step(current) else {
                continue;
            };
            let current = change.state;
            tracing::debug!(
                on_battery = current.on_battery,
                fullscreen = current.fullscreen_app,
                "power state change"
            );
            events::emit(&app, Event::Power(current));
            if change.windows {
                events::on_main(&app, move |main| apply(main, current));
            }
            if change.wallpaper {
                tracing::info!(
                    running = current.wallpaper_engine,
                    "wallpaper engine checked"
                );
                events::on_main(&app, crate::windows::wallpaper::sync);
                crate::wallpaper::republish(&app, app.state::<Arc<AppState>>().inner());
            }
        }
    });
}

fn rest_after_idle(app: &AppHandle) -> Option<u64> {
    let state = app.state::<Arc<AppState>>();
    let minutes = state
        .settings
        .read()
        .map(|settings| settings.performance.rest_after_minutes)
        .unwrap_or(0);
    (minutes > 0).then(|| u64::from(minutes) * 60_000)
}

fn apply(app: &AppHandle, state: PowerState) {
    let settings = app.state::<Arc<AppState>>().settings();
    let performance = &settings.performance;
    let is_hidden = performance.hide_on_fullscreen && state.fullscreen_app;
    let is_resting = performance.rest_when_away && state.away;
    if is_hidden || is_resting {
        crate::windows::edge::hide_all(app);
    } else if performance.hide_on_fullscreen || performance.rest_when_away {
        let _ = crate::windows::edge::sync(app);
    }
    if performance.hide_on_fullscreen {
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
        let has_status = GetSystemPowerStatus(&mut status).is_ok();
        let on_battery = has_status && status.ACLineStatus == 0;
        let energy_saver = has_status && status.SystemStatusFlag == 1;
        let foreground = GetForegroundWindow();
        let mut fullscreen = false;
        let mut owner = 0u32;
        if !foreground.0.is_null() {
            GetWindowThreadProcessId(foreground, Some(&mut owner));
        }
        let is_own = owner == GetCurrentProcessId();
        let desktop_front = foreground.0.is_null() || is_own || is_shell_window(foreground);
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
            energy_saver,
            away: is_locked(),
            desktop_front,
            wallpaper_engine: false,
        }
    }
}

#[cfg(target_os = "windows")]
fn idle_millis() -> Option<u64> {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    unsafe {
        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if !GetLastInputInfo(&mut info).as_bool() {
            return None;
        }
        Some(u64::from(GetTickCount().wrapping_sub(info.dwTime)))
    }
}

#[cfg(not(target_os = "windows"))]
fn idle_millis() -> Option<u64> {
    None
}

#[cfg(target_os = "windows")]
fn is_locked() -> bool {
    use windows::Win32::System::StationsAndDesktops::{
        CloseDesktop, OpenInputDesktop, SwitchDesktop, DESKTOP_CONTROL_FLAGS, DESKTOP_SWITCHDESKTOP,
    };

    unsafe {
        let Ok(desktop) = OpenInputDesktop(
            DESKTOP_CONTROL_FLAGS::default(),
            false,
            DESKTOP_SWITCHDESKTOP,
        ) else {
            return true;
        };
        let is_locked = SwitchDesktop(desktop).is_err();
        let _ = CloseDesktop(desktop);
        is_locked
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

#[cfg(test)]
mod tests {
    use super::*;

    fn state(on_battery: bool, fullscreen_app: bool, away: bool) -> PowerState {
        PowerState {
            on_battery,
            fullscreen_app,
            energy_saver: false,
            away,
            desktop_front: true,
            wallpaper_engine: false,
        }
    }

    #[test]
    fn a_steady_state_is_reported_once() {
        let mut attention = Attention::default();
        let first = attention.step(state(true, false, false)).expect("first");
        assert!(first.windows);
        assert!(attention.step(state(true, false, false)).is_none());
    }

    #[test]
    fn a_battery_change_is_reported_without_touching_windows() {
        let mut attention = Attention::default();
        attention.step(state(false, false, false)).expect("first");
        let change = attention.step(state(true, false, false)).expect("change");
        assert!(!change.windows);
        assert!(change.state.on_battery);
    }

    #[test]
    fn wallpaper_engine_coming_and_going_only_touches_the_wallpaper() {
        let mut attention = Attention::default();
        let without = state(false, false, false);
        let with = PowerState {
            wallpaper_engine: true,
            ..without
        };
        attention.step(without).expect("first");
        let change = attention.step(with).expect("opened");
        assert!(change.wallpaper && !change.windows);
        assert!(attention.step(with).is_none());
        assert!(attention.step(without).expect("closed").wallpaper);
        assert!(
            !attention
                .step(state(true, false, false))
                .expect("battery")
                .wallpaper
        );
    }

    #[test]
    fn going_away_touches_windows() {
        let mut attention = Attention::default();
        attention.step(state(false, false, false)).expect("first");
        let change = attention.step(state(false, false, true)).expect("away");
        assert!(change.windows);
    }

    #[test]
    fn a_state_that_starts_in_fullscreen_is_held_once() {
        let mut attention = Attention::default();
        assert!(attention.step(state(false, true, false)).is_none());
        let change = attention
            .step(state(false, true, false))
            .expect("held state");
        assert!(change.state.fullscreen_app);
    }

    #[test]
    fn entering_fullscreen_waits_for_a_second_reading() {
        let mut attention = Attention::default();
        attention.step(state(false, false, false)).expect("first");
        assert!(attention.step(state(false, true, false)).is_none());
        let change = attention
            .step(state(false, true, false))
            .expect("held state");
        assert!(change.windows);
    }

    #[test]
    fn a_fullscreen_blip_is_not_reported() {
        let mut attention = Attention::default();
        attention.step(state(false, false, false)).expect("first");
        assert!(attention.step(state(false, true, false)).is_none());
        assert!(attention.step(state(false, false, false)).is_none());
        assert!(attention.step(state(false, false, false)).is_none());
    }

    #[test]
    fn fullscreen_is_reported_once_it_stops_changing() {
        let mut attention = Attention::default();
        attention.step(state(false, false, false)).expect("first");
        assert!(attention.step(state(false, true, false)).is_none());
        assert!(attention.step(state(true, true, false)).is_none());
        assert!(attention.step(state(true, true, true)).is_none());
        let change = attention.step(state(true, true, true)).expect("settled");
        assert!(change.windows);
        assert!(change.state.away);
    }

    #[test]
    fn leaving_fullscreen_is_reported_at_once() {
        let mut attention = Attention::default();
        attention.step(state(false, false, false)).expect("first");
        assert!(attention.step(state(false, true, false)).is_none());
        attention.step(state(false, true, false)).expect("entered");
        let change = attention.step(state(false, false, false)).expect("left");
        assert!(change.windows);
        assert!(!change.state.fullscreen_app);
        assert!(attention.step(state(false, false, false)).is_none());
    }
}
