use crate::error::Result;
use crate::windows::monitors;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder};

const PREFIX: &str = "edge-";

pub fn sync(app: &AppHandle) -> Result<()> {
    let monitors = app.available_monitors().unwrap_or_default();
    let mut wanted = Vec::new();
    for (index, monitor) in monitors.iter().enumerate() {
        let id = monitors::key(index, monitor);
        let label = format!("{PREFIX}{id}");
        wanted.push(label.clone());
        let scale = monitor.scale_factor().max(0.5);
        let position = monitor.position();
        let size = monitor.size();
        let x = position.x as f64 / scale;
        let y = position.y as f64 / scale;
        let width = size.width as f64 / scale;
        let height = size.height as f64 / scale;
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.set_position(LogicalPosition::new(x, y));
            let _ = window.set_size(LogicalSize::new(width, height));
            continue;
        }
        let window = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("index.html".into()))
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
            .visible(true)
            .build()?;
        window.set_ignore_cursor_events(true)?;
    }
    for (label, window) in app.webview_windows() {
        if label.starts_with(PREFIX) && !wanted.contains(&label) {
            let _ = window.close();
        }
    }
    Ok(())
}

pub fn set_visible(app: &AppHandle, visible: bool) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(PREFIX) {
            if visible {
                let _ = window.show();
            } else {
                let _ = window.hide();
            }
        }
    }
}
