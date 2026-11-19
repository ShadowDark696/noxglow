use crate::contract::MonitorInfo;
use tauri::{AppHandle, Monitor};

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
