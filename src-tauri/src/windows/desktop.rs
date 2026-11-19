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
        let attached = crate::windows::wallpaper::attach(&window);
        let _ = window.show();
        tracing::info!(
            attached,
            visible = window.is_visible().unwrap_or(false),
            "desktop window attached"
        );
    }
    Ok(())
}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.show();
        let _ = window.set_focus();
    }
}
