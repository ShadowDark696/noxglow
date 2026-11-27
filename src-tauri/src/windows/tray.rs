use crate::contract::Palette;
use crate::error::Result;
use crate::state::AppState;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const LABEL: &str = "tray";
const TRAY_ID: &str = "noxglow";

pub fn install(app: &AppHandle) -> Result<()> {
    if !is_lazy(app) {
        create_popover(app)?;
    }
    let open = MenuItem::with_id(app, "open", "Open player", true, None::<&str>)?;
    let curtain = MenuItem::with_id(app, "curtain", "Clear desk", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Noxglow", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &curtain, &settings, &quit])?;
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(render_icon(&Palette::default(), 0.0))
        .icon_as_template(false)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => crate::windows::show_desktop(app),
            "curtain" => {
                let handle = app.clone();
                std::thread::spawn(move || {
                    if let Err(error) = crate::windows::curtain::toggle(&handle) {
                        tracing::warn!(%error, "curtain toggle failed");
                    }
                });
            }
            "settings" => crate::windows::open_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::windows::open_tray_popover(tray.app_handle());
            }
        })
        .build(app)?;
    spawn_pulse(app.clone());
    Ok(())
}

fn is_lazy(app: &AppHandle) -> bool {
    app.state::<Arc<AppState>>()
        .settings()
        .performance
        .lazy_tray
}

pub fn create_popover(app: &AppHandle) -> Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let window = crate::windows::awake(WebviewWindowBuilder::new(
        app,
        LABEL,
        WebviewUrl::App("index.html".into()),
    ))
    .title("Noxglow")
    .inner_size(380.0, 200.0)
    .transparent(true)
    .decorations(false)
    .resizable(false)
    .shadow(false)
    .skip_taskbar(true)
    .always_on_top(true)
    .focused(false)
    .visible(false)
    .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Focused(false)) && is_lazy(&handle) {
            let app = handle.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(250)).await;
                crate::events::on_main(&app, |main| {
                    if !is_popover_focused(main) {
                        if let Some(window) = main.get_webview_window(LABEL) {
                            let _ = window.destroy();
                        }
                    }
                });
            });
        }
    });
    Ok(())
}

fn spawn_pulse(app: AppHandle) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(66));
        loop {
            interval.tick().await;
            let state = app.state::<Arc<AppState>>();
            let palette = state.palette().unwrap_or_default();
            let energy = state
                .last_beat
                .lock()
                .map(|value| value.energy)
                .unwrap_or_default();
            let playing = state.now_playing().is_playing;
            let level = if playing { energy.clamp(0.0, 1.0) } else { 0.0 };
            let icon = render_icon(&palette, level);
            crate::events::on_main(&app, move |main| {
                if let Some(tray) = main.tray_by_id(TRAY_ID) {
                    let _ = tray.set_icon(Some(icon));
                }
            });
        }
    });
}

pub fn render_icon(palette: &Palette, energy: f32) -> Image<'static> {
    let size = 32u32;
    let mut buffer = vec![0u8; (size * size * 4) as usize];
    let primary = parse_hex(&palette.primary);
    let accent = parse_hex(&palette.accent);
    let center = (size as f32 - 1.0) / 2.0;
    let outer = 12.0 + energy * 2.0;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let distance = (dx * dx + dy * dy).sqrt();
            let offset = ((y * size + x) * 4) as usize;
            if distance <= 8.0 {
                buffer[offset] = primary.0;
                buffer[offset + 1] = primary.1;
                buffer[offset + 2] = primary.2;
                buffer[offset + 3] = 255;
            } else if (outer - 2.5..=outer).contains(&distance) {
                let alpha = (120.0 + energy * 135.0) as u8;
                buffer[offset] = accent.0;
                buffer[offset + 1] = accent.1;
                buffer[offset + 2] = accent.2;
                buffer[offset + 3] = alpha;
            }
        }
    }
    Image::new_owned(buffer, size, size)
}

fn parse_hex(value: &str) -> (u8, u8, u8) {
    let clean = value.trim_start_matches('#');
    if clean.len() < 6 {
        return (124, 92, 255);
    }
    let parse = |range: std::ops::Range<usize>| u8::from_str_radix(&clean[range], 16).unwrap_or(0);
    (parse(0..2), parse(2..4), parse(4..6))
}

pub fn is_popover_focused(app: &AppHandle) -> bool {
    app.get_webview_window(LABEL)
        .and_then(|window| window.is_focused().ok())
        .unwrap_or(false)
}

pub fn hide_popover(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.hide();
    }
}

pub fn local_active(app: &AppHandle) -> bool {
    app.state::<Arc<AppState>>()
        .local_active
        .load(Ordering::SeqCst)
}
