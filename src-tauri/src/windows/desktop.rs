use crate::error::Result;
use crate::windows::monitors;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "desktop";

pub fn create(app: &AppHandle) -> Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let (x, y, width, height) = monitors::primary_geometry(app);
    let window = crate::windows::awake(WebviewWindowBuilder::new(
        app,
        LABEL,
        WebviewUrl::App("index.html".into()),
    ))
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
    use tauri::{Manager, WebviewWindow};
    use windows::core::{BOOL, GUID};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Foundation::{LPARAM, RECT};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetSystemMetrics, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW,
        GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, SM_CXSCREEN, SM_CYSCREEN,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, SetWindowPos, HWND_BOTTOM, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE,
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

    const SHELL_CLASSES: [&str; 8] = [
        "Progman",
        "WorkerW",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "ApplicationFrameWindow",
        "Windows.UI.Core.CoreWindow",
        "CEF-OSC-WIDGET",
        "XamlExplorerHostIslandWindow",
    ];
    const MIN_AREA_PERCENT: i64 = 15;

    struct Probe<'a> {
        manager: Option<&'a IVirtualDesktopManager>,
        own_process: u32,
        screen_area: i64,
        found: bool,
    }

    unsafe fn is_app_window(hwnd: HWND, probe: &Probe) -> bool {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return false;
        }
        if GetWindowTextLengthW(hwnd) == 0 {
            return false;
        }
        let extended = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if extended & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) != 0 {
            return false;
        }
        let mut process = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut process));
        if process == probe.own_process {
            return false;
        }
        let mut name = [0u16; 64];
        let length = GetClassNameW(hwnd, &mut name) as usize;
        let class = String::from_utf16_lossy(&name[..length]);
        if SHELL_CLASSES.contains(&class.as_str()) {
            return false;
        }
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return false;
        }
        let area = i64::from(rect.right - rect.left) * i64::from(rect.bottom - rect.top);
        if area * 100 < probe.screen_area * MIN_AREA_PERCENT {
            return false;
        }
        probe
            .manager
            .map(|manager| {
                manager
                    .IsWindowOnCurrentVirtualDesktop(hwnd)
                    .map(|value| value.as_bool())
                    .unwrap_or(true)
            })
            .unwrap_or(true)
    }

    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let probe = &mut *(lparam.0 as *mut Probe);
        if is_app_window(hwnd, probe) {
            probe.found = true;
            return BOOL(0);
        }
        BOOL(1)
    }

    fn is_desktop_showing(manager: Option<&IVirtualDesktopManager>) -> bool {
        let mut probe = Probe {
            manager,
            own_process: std::process::id(),
            screen_area: unsafe {
                i64::from(GetSystemMetrics(SM_CXSCREEN)) * i64::from(GetSystemMetrics(SM_CYSCREEN))
            },
            found: false,
        };
        unsafe {
            let _ = EnumWindows(Some(visit), LPARAM(&mut probe as *mut Probe as isize));
        }
        !probe.found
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

    fn rebuild_edges(app: &tauri::AppHandle) {
        tracing::info!("virtual desktop changed, rebuilding edge light");
        for (label, edge) in app.webview_windows() {
            if label.starts_with(crate::windows::edge::PREFIX) {
                let _ = edge.destroy();
            }
        }
        if let Err(error) = crate::windows::edge::sync(app) {
            tracing::warn!(%error, "edge light rebuild failed");
        }
    }

    pub fn watch(window: WebviewWindow) {
        std::thread::spawn(move || {
            let manager: Option<IVirtualDesktopManager> = unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL).ok()
            };
            let mut raised = false;
            let mut last_desktop = current_desktop_id();
            loop {
                std::thread::sleep(POLL);
                if window.is_visible().is_err() {
                    break;
                }
                if let Some(manager) = manager.as_ref() {
                    follow_virtual_desktop(manager, &window);
                }
                let desktop = current_desktop_id();
                if desktop.is_some() && desktop != last_desktop {
                    if last_desktop.is_some() {
                        rebuild_edges(window.app_handle());
                    }
                    last_desktop = desktop;
                }
                let wanted = is_desktop_showing(manager.as_ref());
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
