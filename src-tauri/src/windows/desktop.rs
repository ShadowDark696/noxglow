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
        z_order::sink(&window);
        z_order::watch(window.clone());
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
    }
}

#[cfg(target_os = "windows")]
mod z_order {
    use std::time::Duration;
    use tauri::WebviewWindow;
    use windows::core::GUID;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetAncestor, GetClassNameW, GetForegroundWindow, SetWindowPos, GA_ROOT, HWND_BOTTOM,
        HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };

    const POLL: Duration = Duration::from_millis(200);
    const FLAGS: windows::Win32::UI::WindowsAndMessaging::SET_WINDOW_POS_FLAGS =
        windows::Win32::UI::WindowsAndMessaging::SET_WINDOW_POS_FLAGS(
            SWP_NOMOVE.0 | SWP_NOSIZE.0 | SWP_NOACTIVATE.0,
        );

    pub fn sink(window: &WebviewWindow) {
        place(window, HWND_BOTTOM);
    }

    fn raise(window: &WebviewWindow) {
        place(window, HWND_TOPMOST);
    }

    fn place(window: &WebviewWindow, order: HWND) {
        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                let _ = SetWindowPos(HWND(hwnd.0), Some(order), 0, 0, 0, 0, FLAGS);
            }
        }
    }

    fn is_desktop_in_front(window: &WebviewWindow) -> Option<bool> {
        let own = HWND(window.hwnd().ok()?.0);
        unsafe {
            let foreground = GetForegroundWindow();
            if foreground.is_invalid() {
                return None;
            }
            let root = GetAncestor(foreground, GA_ROOT);
            if root == own {
                return None;
            }
            let mut name = [0u16; 64];
            let length = GetClassNameW(root, &mut name) as usize;
            let class = String::from_utf16_lossy(&name[..length]);
            Some(class == "Progman" || class == "WorkerW")
        }
    }

    fn current_desktop_id() -> Option<GUID> {
        use std::os::windows::process::CommandExt;
        let output = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops",
                "/v",
                "CurrentVirtualDesktop",
            ])
            .creation_flags(0x0800_0000)
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let hex = text.split_whitespace().last()?;
        if hex.len() != 32 {
            return None;
        }
        let bytes: Vec<u8> = (0..16)
            .map(|index| u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16))
            .collect::<Result<_, _>>()
            .ok()?;
        Some(GUID::from_values(
            u32::from_le_bytes(bytes[0..4].try_into().ok()?),
            u16::from_le_bytes(bytes[4..6].try_into().ok()?),
            u16::from_le_bytes(bytes[6..8].try_into().ok()?),
            bytes[8..16].try_into().ok()?,
        ))
    }

    fn follow_virtual_desktop(manager: &IVirtualDesktopManager, window: &WebviewWindow) {
        let Ok(hwnd) = window.hwnd() else {
            return;
        };
        let own = HWND(hwnd.0);
        unsafe {
            let on_current = manager
                .IsWindowOnCurrentVirtualDesktop(own)
                .map(|value| value.as_bool())
                .unwrap_or(true);
            if on_current {
                return;
            }
            if let Some(id) = current_desktop_id() {
                let _ = manager.MoveWindowToDesktop(own, &id);
            }
        }
    }

    pub fn watch(window: WebviewWindow) {
        std::thread::spawn(move || {
            let manager: Option<IVirtualDesktopManager> = unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL).ok()
            };
            let mut raised = false;
            loop {
                std::thread::sleep(POLL);
                if window.is_visible().is_err() {
                    break;
                }
                if let Some(manager) = manager.as_ref() {
                    follow_virtual_desktop(manager, &window);
                }
                let Some(wanted) = is_desktop_in_front(&window) else {
                    continue;
                };
                if wanted != raised {
                    raised = wanted;
                    if wanted {
                        raise(&window);
                    } else {
                        sink(&window);
                    }
                }
            }
        });
    }
}
