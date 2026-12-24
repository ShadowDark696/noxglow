#[cfg_attr(not(windows), allow(dead_code))]
pub mod cover;
pub mod curtain;
pub mod desktop;
pub mod edge;
pub mod engine;
pub mod monitors;
#[cfg(windows)]
pub mod pin;
pub mod rest;
pub mod tray;
mod tray_icon;
pub mod wallpaper;

use crate::error::Result;
use std::time::Duration;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub fn bootstrap(app: &AppHandle) -> Result<()> {
    engine::refresh();
    wallpaper::create(app)?;
    desktop::create(app)?;
    edge::sync(app)?;
    tray::install(app)?;
    spawn_topology_watch(app.clone());
    Ok(())
}

pub fn show_desktop(app: &AppHandle) {
    rest::wake_now(app);
    desktop::show(app);
}

pub fn open_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let handle = app.clone();
    std::thread::spawn(move || {
        let builder = crate::windows::awake(WebviewWindowBuilder::new(
            &handle,
            "settings",
            WebviewUrl::App("index.html".into()),
        ))
        .title("Noxglow settings")
        .inner_size(920.0, 640.0)
        .min_inner_size(800.0, 480.0)
        .resizable(true)
        .center()
        .focused(true)
        .always_on_top(true)
        .visible(true);
        match builder.build() {
            Ok(window) => blend_title_bar(&window),
            Err(error) => tracing::warn!(%error, "settings window failed"),
        }
    });
}

#[cfg(windows)]
fn blend_title_bar(window: &tauri::WebviewWindow) {
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    };
    const DARK: u32 = 1;
    const CAPTION: u32 = 0x0017_0E10;
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    for (name, value) in [
        (DWMWA_USE_IMMERSIVE_DARK_MODE, DARK),
        (DWMWA_CAPTION_COLOR, CAPTION),
    ] {
        let _ = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                name,
                (&value as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            )
        };
    }
}

#[cfg(not(windows))]
fn blend_title_bar(_window: &tauri::WebviewWindow) {}

#[cfg(target_os = "windows")]
pub fn show_passive(window: &tauri::WebviewWindow) {
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_SHOWNOACTIVATE};
    match window.hwnd() {
        Ok(hwnd) => unsafe {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        },
        Err(_) => {
            let _ = window.show();
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn show_passive(window: &tauri::WebviewWindow) {
    let _ = window.show();
}

pub fn open_tray_popover(app: &AppHandle) {
    rest::wake_now(app);
    if let Err(error) = tray::create_popover(app) {
        tracing::warn!(%error, "tray popover failed");
    }
    if let Some(window) = app.get_webview_window(tray::LABEL) {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn spawn_topology_watch(app: AppHandle) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(4));
        loop {
            interval.tick().await;
            crate::events::on_main(&app, |main| {
                if let Err(error) = edge::sync(main) {
                    tracing::debug!(%error, "edge window sync failed");
                }
            });
        }
    });
}

#[cfg(target_os = "windows")]
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion --disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows --disable-direct-composition-video-overlays --process-per-site";

pub fn awake<'a, R: tauri::Runtime, M: tauri::Manager<R>>(
    builder: tauri::WebviewWindowBuilder<'a, R, M>,
) -> tauri::WebviewWindowBuilder<'a, R, M> {
    #[cfg(target_os = "windows")]
    let builder = builder.additional_browser_args(BROWSER_ARGS);
    builder
}
