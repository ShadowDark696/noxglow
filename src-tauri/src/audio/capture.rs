use crate::contract::BeatFrame;
use crate::error::Result;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

#[path = "capture_common.rs"]
pub(crate) mod common;
#[cfg(target_os = "linux")]
#[path = "capture_linux.rs"]
pub(crate) mod linux;
#[cfg(target_os = "macos")]
#[path = "capture_macos.rs"]
pub(crate) mod macos;
#[cfg(target_os = "windows")]
#[path = "capture_windows.rs"]
pub(crate) mod windows;

pub static RECORD_TAP: Mutex<Option<Vec<f32>>> = Mutex::new(None);
const TAP_LIMIT: usize = 48000 * 2 * 4;

pub(crate) fn tap_limit() -> usize {
    TAP_LIMIT
}

pub(crate) fn system_tap_open() -> bool {
    #[cfg(target_os = "windows")]
    return !super::app_tap::ACTIVE.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(target_os = "linux")]
    return !linux::app_tap_active();
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    true
}

pub fn tap_start(system_only: bool) {
    if let Ok(mut tap) = RECORD_TAP.lock() {
        *tap = Some(Vec::with_capacity(TAP_LIMIT));
    }
    #[cfg(target_os = "windows")]
    if !system_only {
        super::app_tap::start();
    }
    #[cfg(target_os = "linux")]
    if !system_only {
        linux::app_tap_start();
    }
    let _ = system_only;
}

pub fn tap_stop() {
    #[cfg(target_os = "windows")]
    super::app_tap::stop();
    #[cfg(target_os = "linux")]
    linux::app_tap_stop();
    if let Ok(mut tap) = RECORD_TAP.lock() {
        *tap = None;
    }
}

#[cfg(target_os = "windows")]
pub fn tap_is_open() -> bool {
    RECORD_TAP.lock().is_ok_and(|tap| tap.is_some())
}

pub fn tap_drain() -> Vec<f32> {
    RECORD_TAP
        .lock()
        .ok()
        .and_then(|mut tap| tap.as_mut().map(std::mem::take))
        .unwrap_or_default()
}

pub struct CaptureHandle {
    pub paused: Arc<AtomicBool>,
}

#[cfg(target_os = "windows")]
pub fn start(latest: Arc<Mutex<BeatFrame>>, paused: Arc<AtomicBool>) -> Result<CaptureHandle> {
    windows::start(latest, paused)
}

#[cfg(target_os = "linux")]
pub fn start(latest: Arc<Mutex<BeatFrame>>, paused: Arc<AtomicBool>) -> Result<CaptureHandle> {
    linux::start(latest, paused)
}

#[cfg(target_os = "macos")]
pub fn start(latest: Arc<Mutex<BeatFrame>>, paused: Arc<AtomicBool>) -> Result<CaptureHandle> {
    macos::start(latest, paused)
}
