use crate::contract::BeatFrame;
use crate::error::{AppError, Result};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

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
    loop {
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
                    if paused.load(Ordering::Relaxed) {
                        continue;
                    }
                    mono.clear();
                    let usable = frames_read as usize * block_align;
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
