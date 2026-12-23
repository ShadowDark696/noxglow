use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

const HOLD: Duration = Duration::from_millis(800);

static COVERED: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Area {
    pub fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    fn is_empty(&self) -> bool {
        self.right <= self.left || self.bottom <= self.top
    }

    fn without(self, other: Area) -> Vec<Area> {
        let shared = Area::new(
            self.left.max(other.left),
            self.top.max(other.top),
            self.right.min(other.right),
            self.bottom.min(other.bottom),
        );
        if shared.is_empty() {
            return vec![self];
        }
        [
            Area::new(self.left, self.top, self.right, shared.top),
            Area::new(self.left, shared.bottom, self.right, self.bottom),
            Area::new(self.left, shared.top, shared.left, shared.bottom),
            Area::new(shared.right, shared.top, self.right, shared.bottom),
        ]
        .into_iter()
        .filter(|area| !area.is_empty())
        .collect()
    }
}

pub fn is_buried(target: Area, above: &[Area]) -> bool {
    if target.is_empty() {
        return false;
    }
    let mut open = vec![target];
    for cover in above {
        open = open
            .into_iter()
            .flat_map(|area| area.without(*cover))
            .collect();
        if open.is_empty() {
            return true;
        }
    }
    false
}

#[derive(Default)]
pub struct Gate {
    covered: bool,
    since: Option<Instant>,
}

impl Gate {
    pub fn step(&mut self, buried: bool, now: Instant) -> Option<bool> {
        if !buried {
            self.since = None;
            return std::mem::take(&mut self.covered).then_some(false);
        }
        let since = *self.since.get_or_insert(now);
        if self.covered || now.duration_since(since) < HOLD {
            return None;
        }
        self.covered = true;
        Some(true)
    }
}

pub fn is_covered() -> bool {
    COVERED.load(Ordering::Relaxed)
}

pub fn reset() {
    COVERED.store(false, Ordering::Relaxed);
}

pub fn set(app: &AppHandle, covered: bool) {
    COVERED.store(covered, Ordering::Relaxed);
    crate::events::on_main(app, apply);
    tracing::debug!(covered, "player window covered by other apps");
}

fn apply(app: &AppHandle) {
    let covered = is_covered();
    if let Some(window) = app.get_webview_window(super::desktop::LABEL) {
        show_page(&window, !covered);
        super::rest::set_low_memory(&window, super::rest::is_parked());
    }
}

#[cfg(target_os = "windows")]
fn show_page(window: &tauri::WebviewWindow, visible: bool) {
    let result = window.with_webview(move |webview| unsafe {
        if let Err(error) = webview.controller().SetIsVisible(visible) {
            tracing::debug!(%error, "page visibility could not be set");
        }
    });
    if let Err(error) = result {
        tracing::debug!(%error, "page visibility could not be reached");
    }
}

#[cfg(not(target_os = "windows"))]
fn show_page(_window: &tauri::WebviewWindow, _visible: bool) {}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Area = Area {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };

    #[test]
    fn an_empty_desk_shows_the_player() {
        assert!(!is_buried(SCREEN, &[]));
    }

    #[test]
    fn a_maximized_window_buries_the_player() {
        assert!(is_buried(SCREEN, &[Area::new(-8, -8, 1928, 1048)]));
    }

    #[test]
    fn two_snapped_windows_bury_the_player_together() {
        let halves = [Area::new(0, 0, 960, 1040), Area::new(960, 0, 1920, 1040)];
        assert!(is_buried(SCREEN, &halves));
        assert!(!is_buried(SCREEN, &halves[..1]));
    }

    #[test]
    fn a_thin_gap_keeps_the_player_alive() {
        let windows = [Area::new(0, 0, 950, 1040), Area::new(960, 0, 1920, 1040)];
        assert!(!is_buried(SCREEN, &windows));
    }

    #[test]
    fn a_window_in_the_middle_leaves_four_sides() {
        assert_eq!(SCREEN.without(Area::new(500, 200, 900, 600)).len(), 4);
    }

    #[test]
    fn a_screen_without_size_is_never_buried() {
        assert!(!is_buried(Area::new(0, 0, 0, 0), &[SCREEN]));
    }

    #[test]
    fn covering_waits_and_uncovering_does_not() {
        let start = Instant::now();
        let mut gate = Gate::default();
        assert_eq!(gate.step(true, start), None);
        assert_eq!(gate.step(true, start + HOLD / 2), None);
        assert_eq!(gate.step(true, start + HOLD), Some(true));
        assert_eq!(gate.step(true, start + HOLD * 2), None);
        assert_eq!(gate.step(false, start + HOLD * 2), Some(false));
        assert_eq!(gate.step(false, start + HOLD * 3), None);
    }

    #[test]
    fn a_window_passing_by_does_not_cover() {
        let start = Instant::now();
        let mut gate = Gate::default();
        gate.step(true, start);
        assert_eq!(gate.step(false, start + HOLD / 2), None);
        assert_eq!(gate.step(true, start + HOLD), None);
    }
}
