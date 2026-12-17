use crate::error::Result;
use crate::windows::monitors;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "desktop";

pub static ABOVE_CURTAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn create(app: &AppHandle) -> Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let (x, y, width, height) = monitors::main_geometry(app);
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
    place(&window);
    Ok(())
}

#[cfg(target_os = "windows")]
fn place(window: &WebviewWindow) {
    let _ = window.show();
    z_order::sink(window);
    z_order::watch(window.clone());
    tracing::info!(
        visible = window.is_visible().unwrap_or(false),
        "desktop window shown"
    );
}

#[cfg(not(target_os = "windows"))]
fn place(_window: &WebviewWindow) {}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.show();
    }
}

#[cfg(target_os = "windows")]
mod z_order {
    use std::time::Duration;
    use tauri::WebviewWindow;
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
    const SETTLE: Duration = Duration::from_millis(350);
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
        let mut cloaked = 0u32;
        let _ = windows::Win32::Graphics::Dwm::DwmGetWindowAttribute(
            hwnd,
            windows::Win32::Graphics::Dwm::DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        if cloaked != 0 {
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

    fn claim_shell_focus(window: &WebviewWindow) {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            keybd_event, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VK_MENU,
        };
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};
        let Ok(own) = window.hwnd() else {
            return;
        };
        let own = HWND(own.0);
        unsafe {
            let current = GetForegroundWindow();
            if current == own || !is_shell_desktop(current) {
                return;
            }
            keybd_event(VK_MENU.0 as u8, 0, KEYBD_EVENT_FLAGS(0), 0);
            keybd_event(VK_MENU.0 as u8, 0, KEYEVENTF_KEYUP, 0);
            let _ = SetForegroundWindow(own);
        }
    }

    unsafe fn is_shell_desktop(hwnd: HWND) -> bool {
        let mut buffer = [0u16; 64];
        let length = GetClassNameW(hwnd, &mut buffer);
        let class = String::from_utf16_lossy(&buffer[..length.max(0) as usize]);
        class == "Progman" || class == "WorkerW"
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

    fn parse_desktop_id(text: &str) -> Option<GUID> {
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
        parse_desktop_id(&String::from_utf8_lossy(&output.stdout))
    }

    fn follow_virtual_desktop(manager: &IVirtualDesktopManager, window: &WebviewWindow) -> bool {
        let Ok(hwnd) = window.hwnd() else {
            return false;
        };
        let own = HWND(hwnd.0);
        unsafe {
            let on_current = manager
                .IsWindowOnCurrentVirtualDesktop(own)
                .map(|value| value.as_bool())
                .unwrap_or(true);
            if on_current {
                return false;
            }
            current_desktop_id().is_some_and(|id| manager.MoveWindowToDesktop(own, &id).is_ok())
        }
    }

    fn repaint(window: &WebviewWindow) {
        std::thread::sleep(SETTLE);
        let Ok(size) = window.inner_size() else {
            return;
        };
        let nudged = tauri::PhysicalSize::new(size.width, size.height.saturating_sub(1));
        let _ = window.set_size(nudged);
        std::thread::sleep(Duration::from_millis(60));
        let _ = window.set_size(size);
        let _ = window.hide();
        crate::windows::show_passive(window);
        tracing::debug!("desktop window repainted after a virtual desktop switch");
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
                if manager
                    .as_ref()
                    .is_some_and(|manager| follow_virtual_desktop(manager, &window))
                {
                    repaint(&window);
                    if raised {
                        raise(&window);
                    } else {
                        sink(&window);
                    }
                }
                let showing = is_desktop_showing(manager.as_ref());
                if showing {
                    claim_shell_focus(&window);
                }
                let wanted =
                    super::ABOVE_CURTAIN.load(std::sync::atomic::Ordering::Relaxed) || showing;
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

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_desktop_guid_is_read_from_reg_output() {
            let text = "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VirtualDesktops\r\n    CurrentVirtualDesktop    REG_BINARY    A1B2C3D4E5F60718293A4B5C6D7E8F90\r\n";
            let guid = parse_desktop_id(text).expect("guid");
            assert_eq!(
                guid,
                GUID::from_values(
                    0xD4C3B2A1,
                    0xF6E5,
                    0x1807,
                    [0x29, 0x3A, 0x4B, 0x5C, 0x6D, 0x7E, 0x8F, 0x90]
                )
            );
        }

        #[test]
        fn missing_or_malformed_desktop_ids_are_ignored() {
            assert!(parse_desktop_id("").is_none());
            assert!(parse_desktop_id("CurrentVirtualDesktop REG_BINARY A1B2").is_none());
            assert!(parse_desktop_id(&"z".repeat(32)).is_none());
        }
    }
}
