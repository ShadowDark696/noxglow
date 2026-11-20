use crate::error::Result;
use crate::windows::monitors;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "desktop";

pub fn create(app: &AppHandle) -> Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let (x, y, width, height) = monitors::primary_geometry(app);
    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
        .title("Noxglow")
        .inner_size(width, height)
        .position(x, y)
        .transparent(true)
        .decorations(false)
        .resizable(false)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(false)
        .focused(false)
        .visible(true)
        .build()?;
    #[cfg(target_os = "windows")]
    {
        let _ = window.show();
        sink(&window);
        let handle = window.clone();
        window.on_window_event(move |event| {
            if matches!(event, tauri::WindowEvent::Focused(false)) {
                let handle = handle.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    if !owns_foreground(&handle) {
                        sink(&handle);
                    }
                });
            }
        });
        tracing::info!(
            visible = window.is_visible().unwrap_or(false),
            "desktop window shown"
        );
    }
    Ok(())
}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.show();
        #[cfg(target_os = "windows")]
        sink(&window);
    }
}

#[cfg(target_os = "windows")]
fn sink(window: &tauri::WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let _ = SetWindowPos(
                HWND(hwnd.0),
                Some(HWND_BOTTOM),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(target_os = "windows")]
fn owns_foreground(window: &tauri::WebviewWindow) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, GetForegroundWindow, GA_ROOT};
    let Ok(hwnd) = window.hwnd() else {
        return false;
    };
    unsafe {
        let foreground = GetForegroundWindow();
        GetAncestor(foreground, GA_ROOT) == HWND(hwnd.0)
    }
}
