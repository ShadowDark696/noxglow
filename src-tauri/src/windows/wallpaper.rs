use crate::error::Result;
use crate::state::AppState;
use crate::windows::monitors;
use std::sync::Arc;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "wallpaper";

pub fn create(app: &AppHandle) -> Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let (x, y, width, height) = monitors::primary_geometry(app);
    let enabled = app.state::<Arc<AppState>>().settings().wallpaper.enabled;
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
    .visible(enabled)
    .build()?;
    #[cfg(target_os = "windows")]
    {
        let attached = attach(&window);
        if enabled {
            let _ = window.show();
        }
        tracing::info!(attached, enabled, "wallpaper window attached");
    }
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn attach(window: &WebviewWindow) -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetParent, SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };

    let Ok(handle) = window.hwnd() else {
        return false;
    };
    let own = HWND(handle.0);
    unsafe {
        let Ok(progman) = FindWindowW(w!("Progman"), None) else {
            return false;
        };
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
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
    true
}
