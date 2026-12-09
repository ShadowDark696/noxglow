use super::common::{
    next_step, now_ms, push_frames, restart_delay_ms, run_was_healthy, stalled, to_mono,
    CaptureStep, IDLE_POLL_MS,
};
use super::{tap_limit, CaptureHandle, RECORD_TAP};
use crate::audio::analyzer::Analyzer;
use crate::contract::BeatFrame;
use crate::error::{AppError, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub fn start(latest: Arc<Mutex<BeatFrame>>) -> Result<CaptureHandle> {
    use std::sync::mpsc;

    let paused = Arc::new(AtomicBool::new(true));
    let (ready_tx, ready_rx) = mpsc::channel::<std::result::Result<(), String>>();
    let flag = paused.clone();
    std::thread::Builder::new()
        .name("noxglow-loopback".into())
        .spawn(move || {
            let mut reported = false;
            let mut failures = 0u32;
            loop {
                let began = std::time::Instant::now();
                match run_loopback(&latest, &flag, &ready_tx, &mut reported) {
                    Ok(()) => break,
                    Err(error) => {
                        if !reported {
                            let _ = ready_tx.send(Err(error.to_string()));
                            reported = true;
                        }
                        if run_was_healthy(began.elapsed().as_millis() as u64) {
                            failures = 0;
                        }
                        let delay = restart_delay_ms(failures);
                        failures = failures.saturating_add(1);
                        tracing::warn!(%error, delay_ms = delay, "loopback capture restarting");
                        std::thread::sleep(std::time::Duration::from_millis(delay));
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

fn run_loopback(
    latest: &Arc<Mutex<BeatFrame>>,
    paused: &Arc<AtomicBool>,
    ready: &std::sync::mpsc::Sender<std::result::Result<(), String>>,
    reported: &mut bool,
) -> Result<()> {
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
    let mut last_sample = now_ms();
    loop {
        let paused_now = paused.load(Ordering::Relaxed);
        if stalled(last_sample, now_ms(), streaming, paused_now) {
            return Err(AppError::Audio("loopback stream stalled".into()));
        }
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
                last_sample = now_ms();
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
                    last_sample = now_ms();
                    if super::system_tap_open() {
                        if let Ok(mut tap) = RECORD_TAP.lock() {
                            if let Some(samples) = tap.as_mut() {
                                push_frames(samples, &buffer[..usable], block_align, tap_limit());
                            }
                        }
                    }
                    crate::tv::audio::push(&buffer[..usable], block_align);
                    mono.clear();
                    to_mono(&buffer[..usable], block_align, &mut mono);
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
