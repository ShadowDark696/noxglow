use crate::error::Result;
use crate::windows::{desktop, monitors};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "curtain";

pub fn toggle(app: &AppHandle) -> Result<bool> {
    if let Some(window) = app.get_webview_window(LABEL) {
        desktop::ABOVE_CURTAIN.store(false, Ordering::Relaxed);
        window.close()?;
        return Ok(false);
    }
    let (x, y, width, height) = monitors::primary_geometry(app);
    crate::windows::awake(WebviewWindowBuilder::new(
        app,
        LABEL,
        WebviewUrl::App("index.html".into()),
    ))
    .title("Noxglow curtain")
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
    desktop::ABOVE_CURTAIN.store(true, Ordering::Relaxed);
    Ok(true)
}
