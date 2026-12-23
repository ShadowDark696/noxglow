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
    .minimizable(false)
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
    crate::windows::pin::never_a_game(window);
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
    use crate::windows::cover::{self, Area, Gate};
    use crate::windows::pin;
    use std::time::{Duration, Instant};
    use tauri::{Manager, WebviewWindow};
    use windows::core::{w, BOOL, GUID};
    use windows::Win32::Foundation::{HWND, LPARAM, RECT};
    use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_BINARY};
    use windows::Win32::UI::Shell::{IVirtualDesktopManager, VirtualDesktopManager};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, FindWindowW, GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindow,
        GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, SetForegroundWindow, SetWindowPos, GWL_EXSTYLE, GW_HWNDPREV, HWND_BOTTOM,
        HWND_TOPMOST, SET_WINDOW_POS_FLAGS, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOOWNERZORDER, SWP_NOSIZE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    };

    const POLL: Duration = Duration::from_millis(120);
    const SETTLE: Duration = Duration::from_millis(450);
    const PIN_RETRY: Duration = Duration::from_secs(1);
    const FLAGS: SET_WINDOW_POS_FLAGS =
        SET_WINDOW_POS_FLAGS(SWP_NOMOVE.0 | SWP_NOSIZE.0 | SWP_NOACTIVATE.0 | SWP_NOOWNERZORDER.0);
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
    const MAX_ABOVE: usize = 2000;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Layer {
        Bottom,
        OverShell,
        OverCurtain,
    }

    fn next_layer(now: Layer, curtain: bool, empty: bool, shell_above: bool) -> Layer {
        if curtain {
            Layer::OverCurtain
        } else if empty && (now == Layer::OverShell || shell_above) {
            Layer::OverShell
        } else {
            Layer::Bottom
        }
    }

    pub fn sink(window: &WebviewWindow) {
        place(window, Layer::Bottom);
    }

    fn place(window: &WebviewWindow, layer: Layer) {
        let Ok(own) = window.hwnd() else {
            return;
        };
        unsafe {
            match layer {
                Layer::Bottom => put_after(own, HWND_BOTTOM),
                Layer::OverCurtain => put_after(own, HWND_TOPMOST),
                Layer::OverShell => {
                    put_after(own, HWND_TOPMOST);
                    if let Ok(taskbar) = FindWindowW(w!("Shell_TrayWnd"), None) {
                        if GetWindowLongPtrW(taskbar, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 {
                            put_after(own, taskbar);
                        }
                    }
                }
            }
        }
    }

    unsafe fn put_after(own: HWND, order: HWND) {
        let _ = SetWindowPos(own, Some(order), 0, 0, 0, 0, FLAGS);
    }

    struct Probe<'a> {
        manager: Option<&'a IVirtualDesktopManager>,
        own_process: u32,
        screen_area: i64,
        found: Option<HWND>,
    }

    unsafe fn class_of(hwnd: HWND) -> String {
        let mut name = [0u16; 64];
        let length = GetClassNameW(hwnd, &mut name) as usize;
        String::from_utf16_lossy(&name[..length])
    }

    unsafe fn is_cloaked(hwnd: HWND) -> bool {
        let mut cloaked = 0u32;
        let _ = windows::Win32::Graphics::Dwm::DwmGetWindowAttribute(
            hwnd,
            windows::Win32::Graphics::Dwm::DWMWA_CLOAKED,
            (&mut cloaked as *mut u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        cloaked != 0
    }

    unsafe fn covers_enough(hwnd: HWND, screen_area: i64) -> bool {
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return false;
        }
        let area = i64::from(rect.right - rect.left) * i64::from(rect.bottom - rect.top);
        area * 100 >= screen_area * MIN_AREA_PERCENT
    }

    fn screen_area() -> i64 {
        unsafe {
            i64::from(GetSystemMetrics(SM_CXSCREEN)) * i64::from(GetSystemMetrics(SM_CYSCREEN))
        }
    }

    unsafe fn is_shell_backdrop(hwnd: HWND, screen_area: i64) -> bool {
        IsWindowVisible(hwnd).as_bool()
            && matches!(class_of(hwnd).as_str(), "Progman" | "WorkerW")
            && covers_enough(hwnd, screen_area)
            && !is_cloaked(hwnd)
    }

    unsafe fn is_app_window(hwnd: HWND, probe: &Probe) -> bool {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() || is_cloaked(hwnd) {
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
        if process == probe.own_process || SHELL_CLASSES.contains(&class_of(hwnd).as_str()) {
            return false;
        }
        if !covers_enough(hwnd, probe.screen_area) {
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
        if is_shell_backdrop(hwnd, probe.screen_area) {
            return BOOL(0);
        }
        if is_app_window(hwnd, probe) {
            probe.found = Some(hwnd);
            return BOOL(0);
        }
        BOOL(1)
    }

    fn front_app(manager: Option<&IVirtualDesktopManager>) -> Option<HWND> {
        let mut probe = Probe {
            manager,
            own_process: std::process::id(),
            screen_area: screen_area(),
            found: None,
        };
        unsafe {
            let _ = EnumWindows(Some(visit), LPARAM(&mut probe as *mut Probe as isize));
        }
        probe.found
    }

    struct Pile<'a> {
        probe: Probe<'a>,
        own: HWND,
        areas: Vec<Area>,
    }

    unsafe fn solid_area(hwnd: HWND) -> Option<Area> {
        let see_through = WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0 | WS_EX_NOREDIRECTIONBITMAP.0;
        if GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & see_through != 0 {
            return None;
        }
        let mut rect = RECT::default();
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut rect as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        )
        .ok()?;
        Some(Area::new(rect.left, rect.top, rect.right, rect.bottom))
    }

    unsafe extern "system" fn pile_up(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let pile = &mut *(lparam.0 as *mut Pile);
        if hwnd == pile.own {
            return BOOL(0);
        }
        if is_app_window(hwnd, &pile.probe) {
            pile.areas.extend(solid_area(hwnd));
        }
        BOOL(1)
    }

    fn work_area(own: HWND) -> Option<Area> {
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let found =
            unsafe { GetMonitorInfoW(MonitorFromWindow(own, MONITOR_DEFAULTTONEAREST), &mut info) };
        let work = info.rcWork;
        found
            .as_bool()
            .then(|| Area::new(work.left, work.top, work.right, work.bottom))
    }

    fn is_buried(window: &WebviewWindow, manager: Option<&IVirtualDesktopManager>) -> bool {
        let Ok(own) = window.hwnd() else {
            return false;
        };
        let Some(target) = work_area(own) else {
            return false;
        };
        let mut pile = Pile {
            probe: Probe {
                manager,
                own_process: std::process::id(),
                screen_area: screen_area(),
                found: None,
            },
            own,
            areas: Vec::new(),
        };
        unsafe {
            let _ = EnumWindows(Some(pile_up), LPARAM(&mut pile as *mut Pile as isize));
        }
        cover::is_buried(target, &pile.areas)
    }

    fn is_shell_above(window: &WebviewWindow) -> bool {
        let Ok(own) = window.hwnd() else {
            return false;
        };
        let area = screen_area();
        let mut current = own;
        for _ in 0..MAX_ABOVE {
            let Ok(above) = (unsafe { GetWindow(current, GW_HWNDPREV) }) else {
                return false;
            };
            if unsafe { is_shell_backdrop(above, area) } {
                return true;
            }
            current = above;
        }
        false
    }

    fn hand_focus_over(window: &WebviewWindow, app: HWND) {
        let Ok(own) = window.hwnd() else {
            return;
        };
        unsafe {
            let front = GetForegroundWindow();
            let is_lost = front.is_invalid()
                || front == own
                || is_cloaked(front)
                || matches!(class_of(front).as_str(), "Progman" | "WorkerW");
            if is_lost {
                let taken = SetForegroundWindow(app).as_bool();
                tracing::debug!(taken, "focus handed to the app on this desktop");
            }
        }
    }

    fn desktop_id(bytes: &[u8]) -> Option<GUID> {
        let bytes: &[u8; 16] = bytes.try_into().ok()?;
        let tail = <[u8; 8]>::try_from(&bytes[8..]).ok()?;
        Some(GUID::from_values(
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            u16::from_le_bytes([bytes[4], bytes[5]]),
            u16::from_le_bytes([bytes[6], bytes[7]]),
            tail,
        ))
    }

    fn current_desktop_id() -> Option<GUID> {
        let mut bytes = [0u8; 16];
        let mut size = bytes.len() as u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops"),
                w!("CurrentVirtualDesktop"),
                RRF_RT_REG_BINARY,
                None,
                Some(bytes.as_mut_ptr().cast()),
                Some(&mut size),
            )
        };
        (status.is_ok()).then(|| desktop_id(&bytes[..size as usize]))?
    }

    fn is_here(manager: &IVirtualDesktopManager, own: HWND) -> bool {
        unsafe { manager.IsWindowOnCurrentVirtualDesktop(own) }
            .map(|value| value.as_bool())
            .unwrap_or(true)
    }

    fn move_here(manager: &IVirtualDesktopManager, window: &WebviewWindow, id: Option<GUID>) {
        let (Ok(own), Some(id)) = (window.hwnd(), id) else {
            return;
        };
        if unsafe { manager.MoveWindowToDesktop(own, &id) }.is_err() {
            return;
        }
        std::thread::sleep(SETTLE);
        if let Ok(size) = window.inner_size() {
            let nudged = tauri::PhysicalSize::new(size.width, size.height.saturating_sub(1));
            let _ = window.set_size(nudged);
            std::thread::sleep(Duration::from_millis(60));
            let _ = window.set_size(size);
        }
        tracing::debug!("desktop window moved to the current virtual desktop");
    }

    pub fn watch(window: WebviewWindow) {
        std::thread::spawn(move || {
            let manager: Option<IVirtualDesktopManager> = unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_ALL).ok()
            };
            let mut layer = Layer::Bottom;
            let mut desktop = current_desktop_id();
            let mut settling: Option<Instant> = None;
            let mut pinned = false;
            let mut retry = Instant::now();
            let mut gate = Gate::default();
            cover::reset();
            loop {
                std::thread::sleep(POLL);
                let Ok(visible) = window.is_visible() else {
                    break;
                };
                let now = current_desktop_id();
                if now != desktop {
                    desktop = now;
                    settling = Some(Instant::now() + SETTLE);
                    if let Some(covered) = gate.step(false, Instant::now()) {
                        cover::set(window.app_handle(), covered);
                    }
                    if layer == Layer::OverShell {
                        layer = Layer::Bottom;
                        place(&window, layer);
                    }
                }
                if !visible {
                    continue;
                }
                if window.is_minimized().unwrap_or(false) {
                    crate::windows::show_passive(&window);
                    layer = Layer::Bottom;
                    place(&window, layer);
                }
                if let (Some(manager), Ok(own)) = (manager.as_ref(), window.hwnd()) {
                    let here = is_here(manager, own);
                    if (!pinned && Instant::now() >= retry) || !here {
                        let before = pinned;
                        pinned = pin::to_every_desktop(own);
                        retry = Instant::now() + PIN_RETRY;
                        if pinned != before {
                            tracing::info!(pinned, "desktop window on every virtual desktop");
                        }
                        if !here && !pinned {
                            move_here(manager, &window, desktop);
                            place(&window, layer);
                        }
                    }
                }
                if settling.is_some_and(|until| Instant::now() < until) {
                    continue;
                }
                let app = front_app(manager.as_ref());
                if settling.take().is_some() {
                    if let Some(app) = app {
                        hand_focus_over(&window, app);
                    }
                }
                let curtain = super::ABOVE_CURTAIN.load(std::sync::atomic::Ordering::Relaxed);
                let empty = app.is_none();
                let covered = empty && layer == Layer::Bottom && is_shell_above(&window);
                let wanted = next_layer(layer, curtain, empty, covered);
                if wanted != layer {
                    layer = wanted;
                    place(&window, layer);
                }
                let buried = !empty
                    && layer == Layer::Bottom
                    && !crate::audio::capture::tap_is_open()
                    && is_buried(&window, manager.as_ref());
                if let Some(covered) = gate.step(buried, Instant::now()) {
                    cover::set(window.app_handle(), covered);
                }
            }
        });
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_desktop_guid_is_read_from_the_registry_bytes() {
            let bytes = [
                0x33, 0x22, 0x11, 0x00, 0x55, 0x44, 0x77, 0x66, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD,
                0xEE, 0xFF,
            ];
            assert_eq!(
                desktop_id(&bytes),
                Some(GUID::from_u128(0x00112233_4455_6677_8899_AABBCCDDEEFF))
            );
        }

        #[test]
        fn malformed_desktop_ids_are_ignored() {
            assert_eq!(desktop_id(&[]), None);
            assert_eq!(desktop_id(&[1; 15]), None);
        }

        #[test]
        fn an_empty_desktop_does_not_need_the_window_on_top() {
            assert_eq!(next_layer(Layer::Bottom, false, true, false), Layer::Bottom);
        }

        #[test]
        fn show_desktop_lifts_the_window_until_an_app_comes_back() {
            let lifted = next_layer(Layer::Bottom, false, true, true);
            assert_eq!(lifted, Layer::OverShell);
            assert_eq!(next_layer(lifted, false, true, false), Layer::OverShell);
            assert_eq!(next_layer(lifted, false, false, false), Layer::Bottom);
        }

        #[test]
        fn closing_the_curtain_sinks_the_window_again() {
            let over = next_layer(Layer::Bottom, true, false, false);
            assert_eq!(over, Layer::OverCurtain);
            assert_eq!(next_layer(over, false, true, false), Layer::Bottom);
        }
    }
}
