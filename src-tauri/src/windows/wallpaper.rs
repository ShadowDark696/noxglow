use crate::error::Result;
use crate::windows::monitors;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "wallpaper";

pub fn create(app: &AppHandle) -> Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let (x, y, width, height) = monitors::primary_geometry(app);
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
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
    #[cfg(target_os = "windows")]
    {
        attach(&window);
    }
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn attach(window: &WebviewWindow) -> bool {
    use windows::core::w;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SendMessageTimeoutW, SetParent, SetWindowPos, HWND_BOTTOM, SMTO_NORMAL,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };

    let Ok(handle) = window.hwnd() else {
        return false;
    };
    let raw = handle.0 as isize;
    let own = HWND(raw as *mut core::ffi::c_void);
    unsafe {
        let progman = FindWindowW(w!("Progman"), None);
        if let Ok(progman) = progman {
            let mut result = 0usize;
            let _ = SendMessageTimeoutW(
                progman,
                0x052C,
                WPARAM(0),
                LPARAM(0),
                SMTO_NORMAL,
                1000,
                Some(&mut result),
            );
        }
        if let Some(parent) = worker_parent() {
            if SetParent(own, Some(parent)).is_ok() {
                let _ = SetWindowPos(
                    own,
                    Some(HWND_BOTTOM),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                return true;
            }
        }
    }
    false
}

#[cfg(target_os = "windows")]
fn worker_parent() -> Option<windows::Win32::Foundation::HWND> {
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW};

    unsafe {
        let mut current = HWND(std::ptr::null_mut());
        loop {
            let next = FindWindowExW(None, Some(current), w!("WorkerW"), None).ok()?;
            if next.0.is_null() {
                break;
            }
            let view = FindWindowExW(Some(next), None, w!("SHELLDLL_DefView"), None);
            if let Ok(view) = view {
                if !view.0.is_null() {
                    let sibling = FindWindowExW(None, Some(next), w!("WorkerW"), None);
                    if let Ok(sibling) = sibling {
                        if !sibling.0.is_null() {
                            return Some(sibling);
                        }
                    }
                    return Some(next);
                }
            }
            current = next;
        }
        FindWindowW(w!("Progman"), None).ok()
    }
}
