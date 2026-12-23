use crate::contract::MemorySaver;
use crate::error::Result;
use crate::state::AppState;
use crate::windows::{engine, monitors};
use std::sync::Arc;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "wallpaper";
const SYSTEM_HOME: &str = "system";

pub fn stays_at_rest(app: &AppHandle) -> bool {
    let settings = app.state::<Arc<AppState>>().settings();
    engine::shows_ours(&settings.wallpaper)
        && settings.wallpaper.home != SYSTEM_HOME
        && settings.performance.memory_saver != MemorySaver::Max
}

pub fn create(app: &AppHandle) -> Result<()> {
    let is_resting = crate::windows::rest::is_parked() && !stays_at_rest(app);
    if app.get_webview_window(LABEL).is_some() || is_resting {
        return Ok(());
    }
    if !is_wanted(app) {
        return Ok(());
    }
    let (x, y, width, height) = monitors::main_geometry(app);
    let window = crate::windows::awake(WebviewWindowBuilder::new(
        app,
        LABEL,
        WebviewUrl::App("index.html".into()),
    ))
    .title("Noxglow wallpaper")
    .inner_size(width, height)
    .position(x, y)
    .transparent(true)
    .decorations(false)
    .resizable(false)
    .shadow(false)
    .skip_taskbar(true)
    .focused(false)
    .visible(true)
    .build()?;
    place(&window);
    Ok(())
}

fn is_wanted(app: &AppHandle) -> bool {
    engine::shows_ours(&app.state::<Arc<AppState>>().settings().wallpaper)
}

pub fn sync(app: &AppHandle) {
    let window = app.get_webview_window(LABEL);
    let result = match window {
        Some(window) if is_wanted(app) => window.show().map_err(Into::into),
        Some(window) => window.destroy().map_err(Into::into),
        None => create(app),
    };
    if let Err(error) = result {
        tracing::warn!(%error, "wallpaper window could not be synced");
    }
}

#[cfg(target_os = "windows")]
fn place(window: &WebviewWindow) {
    let attached = attach(window);
    let _ = window.show();
    tracing::info!(attached, "wallpaper window attached");
}

#[cfg(not(target_os = "windows"))]
fn place(_window: &WebviewWindow) {}

#[cfg(target_os = "windows")]
pub fn attach(window: &WebviewWindow) -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetWindowLongPtrW, SetParent, SetWindowLongPtrW, SetWindowPos, GWL_STYLE,
        HWND_TOP, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_CHILD, WS_POPUP,
    };

    let Ok(handle) = window.hwnd() else {
        return false;
    };
    let own = HWND(handle.0);
    crate::windows::edge::show_on_every_desktop(window);
    unsafe {
        let Ok(progman) = FindWindowW(w!("Progman"), None) else {
            return false;
        };
        let style = GetWindowLongPtrW(own, GWL_STYLE);
        SetWindowLongPtrW(
            own,
            GWL_STYLE,
            (style | WS_CHILD.0 as isize) & !(WS_POPUP.0 as isize),
        );
        if SetParent(own, Some(progman)).is_err() {
            return false;
        }
        let _ = SetWindowPos(
            own,
            Some(HWND_TOP),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
    true
}
