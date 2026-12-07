use crate::contract::BeatFrame;
use crate::error::{AppError, Result};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

#[cfg(target_os = "windows")]
const IDLE_POLL_MS: u64 = 250;

#[cfg(target_os = "windows")]
#[derive(Debug, PartialEq, Eq)]
enum CaptureStep {
    Read,
    Resume,
    Pause,
    Idle,
}

#[cfg(target_os = "windows")]
fn next_step(paused: bool, streaming: bool) -> CaptureStep {
    match (paused, streaming) {
        (false, true) => CaptureStep::Read,
        (false, false) => CaptureStep::Resume,
        (true, true) => CaptureStep::Pause,
        (true, false) => CaptureStep::Idle,
    }
}

pub static RECORD_TAP: Mutex<Option<Vec<f32>>> = Mutex::new(None);
const TAP_LIMIT: usize = 48000 * 2 * 4;

pub fn tap_start() {
    if let Ok(mut tap) = RECORD_TAP.lock() {
        *tap = Some(Vec::with_capacity(TAP_LIMIT));
    }
    #[cfg(target_os = "windows")]
    super::app_tap::start();
}

pub fn tap_stop() {
    #[cfg(target_os = "windows")]
    super::app_tap::stop();
    if let Ok(mut tap) = RECORD_TAP.lock() {
        *tap = None;
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn push_frames(samples: &mut Vec<f32>, bytes: &[u8], block_align: usize) {
    if samples.len() >= TAP_LIMIT {
        return;
    }
    for frame in bytes.chunks_exact(block_align) {
        let left = f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
        let right = if block_align >= 8 {
            f32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]])
        } else {
            left
        };
        samples.push(left);
        samples.push(right);
    }
}

#[cfg(target_os = "windows")]
fn system_tap_open() -> bool {
    #[cfg(target_os = "windows")]
    return !super::app_tap::ACTIVE.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(not(target_os = "windows"))]
    true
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
pub fn start(latest: Arc<Mutex<BeatFrame>>) -> Result<CaptureHandle> {
    use std::sync::mpsc;

    let paused = Arc::new(AtomicBool::new(true));
    let (ready_tx, ready_rx) = mpsc::channel::<std::result::Result<(), String>>();
    let flag = paused.clone();
    std::thread::Builder::new()
        .name("noxglow-loopback".into())
        .spawn(move || {
            let mut reported = false;
            loop {
                match run_loopback(&latest, &flag, &ready_tx, &mut reported) {
                    Ok(()) => break,
                    Err(error) => {
                        if !reported {
                            let _ = ready_tx.send(Err(error.to_string()));
                            reported = true;
                        }
                        tracing::warn!(%error, "loopback capture restarting");
                        std::thread::sleep(std::time::Duration::from_secs(2));
                    }
                }
            }
        })
        .map_err(|error| AppError::Audio(error.to_string()))?;
    match ready_rx.recv_timeout(std::time::Duration::from_secs(6)) {
        Ok(Ok(())) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            Ok(CaptureHandle { paused })
        }
        Ok(Err(message)) => Err(AppError::Audio(message)),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            Err(AppError::Audio("capture thread exited".into()))
        }
    }
}

#[cfg(target_os = "windows")]
fn run_loopback(
    latest: &Arc<Mutex<BeatFrame>>,
    paused: &Arc<AtomicBool>,
    ready: &std::sync::mpsc::Sender<std::result::Result<(), String>>,
    reported: &mut bool,
) -> Result<()> {
    use crate::audio::analyzer::Analyzer;
    use std::sync::atomic::Ordering;
    use wasapi::{
        initialize_mta, AudioCaptureClient, DeviceEnumerator, Direction, SampleType, StreamMode,
        WaveFormat,
    };

    let _ = initialize_mta();
    let enumerator = DeviceEnumerator::new().map_err(|error| AppError::Audio(error.to_string()))?;
    let device = enumerator
        .get_default_device(Direction::Render)
        .map_err(|error| AppError::Audio(error.to_string()))?;
    let mut client = device
        .get_iaudioclient()
        .map_err(|error| AppError::Audio(error.to_string()))?;
    let format = WaveFormat::new(32, 32, SampleType::Float, 48000, 2, None);
    let block_align = format.get_blockalign() as usize;
    let (default_period, _) = client
        .get_device_period()
        .map_err(|error| AppError::Audio(error.to_string()))?;
    let mode = StreamMode::EventsShared {
        autoconvert: true,
        buffer_duration_hns: default_period,
    };
    client
        .initialize_client(&format, Direction::Capture, mode, None)
        .map_err(|error| AppError::Audio(error.to_string()))?;
    let event = client
        .set_get_eventhandle()
        .map_err(|error| AppError::Audio(error.to_string()))?;
    let capture: AudioCaptureClient = client
        .get_audiocaptureclient()
        .map_err(|error| AppError::Audio(error.to_string()))?;
    client
        .start_stream()
        .map_err(|error| AppError::Audio(error.to_string()))?;
    if !*reported {
        let _ = ready.send(Ok(()));
        *reported = true;
        tracing::info!("system audio loopback running");
    }
    let mut analyzer = Analyzer::new(48000.0);
    let mut buffer = vec![0u8; block_align * 1024];
    let mut mono: Vec<f32> = Vec::with_capacity(4096);
    let mut streaming = true;
    loop {
        let paused_now = paused.load(Ordering::Relaxed);
        match next_step(paused_now, streaming) {
            CaptureStep::Read => {}
            CaptureStep::Pause => {
                std::thread::sleep(std::time::Duration::from_millis(IDLE_POLL_MS));
                if paused.load(Ordering::Relaxed) {
                    let _ = client.stop_stream();
                    streaming = false;
                    tracing::debug!("system audio loopback paused");
                }
                continue;
            }
            CaptureStep::Idle => {
                std::thread::sleep(std::time::Duration::from_millis(IDLE_POLL_MS));
                continue;
            }
            CaptureStep::Resume => {
                client
                    .start_stream()
                    .map_err(|error| AppError::Audio(error.to_string()))?;
                analyzer = Analyzer::new(48000.0);
                streaming = true;
                tracing::debug!("system audio loopback resumed");
            }
        }
        event
            .wait_for_event(200)
            .map_err(|error| AppError::Audio(error.to_string()))?;
        loop {
            match capture.get_next_packet_size() {
                Ok(Some(frames)) if frames > 0 => {
                    let needed = frames as usize * block_align;
                    if buffer.len() < needed {
                        buffer.resize(needed, 0);
                    }
                    let (frames_read, _) = capture
                        .read_from_device(&mut buffer[..needed])
                        .map_err(|error| AppError::Audio(error.to_string()))?;
                    let usable = frames_read as usize * block_align;
                    if system_tap_open() {
                        if let Ok(mut tap) = RECORD_TAP.lock() {
                            if let Some(samples) = tap.as_mut() {
                                push_frames(samples, &buffer[..usable], block_align);
                            }
                        }
                    }
                    crate::tv::audio::push(&buffer[..usable], block_align);
                    mono.clear();
                    for frame in buffer[..usable].chunks_exact(block_align) {
                        let left = f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
                        if block_align >= 8 {
                            let right =
                                f32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]]);
                            mono.push((left + right) * 0.5);
                        } else {
                            mono.push(left);
                        }
                    }
                    for frame in analyzer.push(&mono) {
                        if let Ok(mut slot) = latest.lock() {
                            *slot = frame;
                        }
                    }
                }
                _ => break,
            }
        }
    }
}

#[cfg(target_os = "macos")]
pub fn start(_latest: Arc<Mutex<BeatFrame>>) -> Result<CaptureHandle> {
    Err(AppError::NotConfigured(
        "ScreenCaptureKit loopback capture is not implemented yet".into(),
    ))
}

#[cfg(target_os = "linux")]
pub fn start(_latest: Arc<Mutex<BeatFrame>>) -> Result<CaptureHandle> {
    Err(AppError::NotConfigured(
        "PipeWire monitor capture is not implemented yet".into(),
    ))
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    fn silence_stops_the_stream_once() {
        assert_eq!(next_step(true, true), CaptureStep::Pause);
        assert_eq!(next_step(true, false), CaptureStep::Idle);
    }

    #[test]
    fn music_starts_the_stream_again() {
        assert_eq!(next_step(false, false), CaptureStep::Resume);
        assert_eq!(next_step(false, true), CaptureStep::Read);
    }

    #[test]
    fn reading_never_restarts_a_running_stream() {
        let mut streaming = true;
        for _ in 0..3 {
            if next_step(false, streaming) == CaptureStep::Resume {
                streaming = true;
            }
            assert_eq!(next_step(false, streaming), CaptureStep::Read);
        }
    }
}
