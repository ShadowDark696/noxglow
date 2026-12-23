use crate::error::Result;
use crate::events::Event;
use crate::state::AppState;
use crate::windows::monitors;
use std::sync::Arc;
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const PREFIX: &str = "edge-";

pub fn sync(app: &AppHandle) -> Result<()> {
    if crate::windows::rest::is_parked() {
        return Ok(());
    }
    let edge = app.state::<Arc<AppState>>().settings().edge;
    #[cfg(windows)]
    {
        if crate::edge_light::can_draw(edge.style) {
            close_pages(app);
            let owner = app.get_webview_window(crate::windows::desktop::LABEL);
            crate::edge_light::sync(app, owner.and_then(|owner| owner.hwnd().ok()));
            return Ok(());
        }
        crate::edge_light::close();
    }
    let screens = app.available_monitors().unwrap_or_default();
    let mut wanted = Vec::new();
    for (index, monitor) in screens.iter().enumerate() {
        let id = monitors::key(index, monitor);
        let label = format!("{PREFIX}{id}");
        wanted.push(label.clone());
        let (x, y, width, height) = monitors::geometry(monitor);
        let enabled = edge.enabled && edge.per_monitor.get(&id).copied().unwrap_or(true);
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.set_position(LogicalPosition::new(x, y));
            let _ = window.set_size(LogicalSize::new(width, height));
            follow_owner(app, &window);
            set_window_visible(&window, enabled);
            continue;
        }
        if !enabled {
            continue;
        }
        let window = crate::windows::awake(WebviewWindowBuilder::new(
            app,
            &label,
            WebviewUrl::App("index.html".into()),
        ))
        .title("Noxglow edge")
        .inner_size(width, height)
        .position(x, y)
        .transparent(true)
        .decorations(false)
        .resizable(false)
        .shadow(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .focused(false)
        .visible(enabled)
        .build()?;
        window.set_ignore_cursor_events(true)?;
        show_on_every_desktop(&window);
        follow_owner(app, &window);
    }
    for (label, window) in app.webview_windows() {
        if label.starts_with(PREFIX) && !wanted.contains(&label) {
            let _ = window.close();
        }
    }
    Ok(())
}

fn close_pages(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(PREFIX) {
            let _ = window.destroy();
        }
    }
}

pub fn close(app: &AppHandle) {
    #[cfg(windows)]
    crate::edge_light::close();
    close_pages(app);
}

#[cfg(windows)]
pub fn hear(app: &AppHandle, event: &Event) {
    match event {
        Event::Power(power) => crate::edge_light::note_power(app, *power),
        Event::Settings(_) | Event::Palette(_) | Event::NowPlaying(_) => {
            crate::edge_light::refresh(app);
        }
        _ => {}
    }
}

#[cfg(not(windows))]
pub fn hear(_app: &AppHandle, _event: &Event) {}

pub fn hide_all(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(PREFIX) {
            let _ = window.hide();
        }
    }
}

fn set_window_visible(window: &WebviewWindow, visible: bool) {
    if visible {
        crate::windows::show_passive(window);
    } else {
        let _ = window.hide();
    }
}

#[cfg(windows)]
fn follow_owner(app: &AppHandle, window: &WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowLongPtrW, GWLP_HWNDPARENT};
    let Some(owner) = app.get_webview_window(crate::windows::desktop::LABEL) else {
        return;
    };
    let (Ok(own), Ok(owner)) = (window.hwnd(), owner.hwnd()) else {
        return;
    };
    unsafe {
        SetWindowLongPtrW(own, GWLP_HWNDPARENT, owner.0 as isize);
    }
}

#[cfg(not(windows))]
fn follow_owner(_app: &AppHandle, _window: &WebviewWindow) {}

#[cfg(windows)]
pub fn show_on_every_desktop(window: &WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
    };
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let wanted = (style | WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_APPWINDOW.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted);
    }
    crate::windows::pin::never_a_game(window);
}

#[cfg(not(windows))]
pub fn show_on_every_desktop(_window: &WebviewWindow) {}
