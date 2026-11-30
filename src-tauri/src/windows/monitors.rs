use crate::contract::MonitorInfo;
use tauri::{AppHandle, Manager, Monitor};

pub fn list(app: &AppHandle) -> Vec<MonitorInfo> {
    let monitors = app.available_monitors().unwrap_or_default();
    let primary = primary_key(app);
    monitors
        .iter()
        .enumerate()
        .map(|(index, monitor)| {
            let key = key(index, monitor);
            MonitorInfo {
                id: key.clone(),
                name: monitor
                    .name()
                    .cloned()
                    .unwrap_or_else(|| format!("Display {}", index + 1)),
                primary: primary.as_deref() == Some(key.as_str()),
            }
        })
        .collect()
}

pub fn key(index: usize, monitor: &Monitor) -> String {
    let position = monitor.position();
    let size = monitor.size();
    format!(
        "{index}-{}-{}-{}-{}",
        position.x, position.y, size.width, size.height
    )
}

pub fn primary_key(app: &AppHandle) -> Option<String> {
    let primary = app.primary_monitor().ok().flatten()?;
    let monitors = app.available_monitors().ok()?;
    let position = primary.position();
    let size = primary.size();
    monitors
        .iter()
        .position(|monitor| monitor.position() == position && monitor.size() == size)
        .map(|index| key(index, &monitors[index]))
}

pub fn geometry(monitor: &Monitor) -> (f64, f64, f64, f64) {
    let scale = monitor.scale_factor().max(0.5);
    let position = monitor.position();
    let size = monitor.size();
    (
        position.x as f64 / scale,
        position.y as f64 / scale,
        size.width as f64 / scale,
        size.height as f64 / scale,
    )
}

pub fn primary_geometry(app: &AppHandle) -> (f64, f64, f64, f64) {
    app.primary_monitor()
        .ok()
        .flatten()
        .map(|monitor| geometry(&monitor))
        .unwrap_or((0.0, 0.0, 1920.0, 1080.0))
}

fn main_monitor(app: &AppHandle) -> Option<Monitor> {
    let wanted = app
        .state::<std::sync::Arc<crate::state::AppState>>()
        .settings()
        .display
        .main;
    let monitors = app.available_monitors().unwrap_or_default();
    wanted
        .and_then(|wanted| {
            monitors
                .iter()
                .enumerate()
                .find(|(index, monitor)| key(*index, monitor) == wanted)
                .map(|(_, monitor)| monitor.clone())
        })
        .or_else(|| app.primary_monitor().ok().flatten())
}

pub fn main_geometry(app: &AppHandle) -> (f64, f64, f64, f64) {
    main_monitor(app)
        .map(|monitor| geometry(&monitor))
        .unwrap_or_else(|| primary_geometry(app))
}

fn virtual_origin(app: &AppHandle) -> (i32, i32) {
    app.available_monitors()
        .unwrap_or_default()
        .iter()
        .fold((0, 0), |(x, y), monitor| {
            let position = monitor.position();
            (x.min(position.x), y.min(position.y))
        })
}

pub fn apply_main(app: &AppHandle) {
    let Some(monitor) = main_monitor(app) else {
        return;
    };
    let position = *monitor.position();
    let size = *monitor.size();
    if let Some(window) = app.get_webview_window(crate::windows::desktop::LABEL) {
        let _ = window.set_position(position);
        let _ = window.set_size(size);
    }
    if let Some(window) = app.get_webview_window(crate::windows::wallpaper::LABEL) {
        let (x, y) = virtual_origin(app);
        let _ = window.set_position(tauri::PhysicalPosition::new(position.x - x, position.y - y));
        let _ = window.set_size(size);
    }
    tracing::info!(name = ?monitor.name(), "main screen moved");
}
