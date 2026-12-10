use super::common::{
    next_step, now_ms, push_frames, restart_delay_ms, run_was_healthy, stalled, to_mono,
    CaptureStep, IDLE_POLL_MS,
};
use super::{system_tap_open, tap_limit, CaptureHandle, RECORD_TAP};
use crate::audio::analyzer::Analyzer;
use crate::contract::BeatFrame;
use crate::error::{AppError, Result};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const SAMPLE_RATE: f32 = 48000.0;

pub fn start(latest: Arc<Mutex<BeatFrame>>) -> Result<CaptureHandle> {
    use std::sync::mpsc;

    let paused = Arc::new(AtomicBool::new(true));
    let (ready_tx, ready_rx) = mpsc::channel::<std::result::Result<(), String>>();
    let flag = paused.clone();
    std::thread::Builder::new()
        .name("noxglow-screencapturekit".into())
        .spawn(move || {
            let mut reported = false;
            let mut failures = 0u32;
            loop {
                let began = std::time::Instant::now();
                match run_capture(&latest, &flag, &ready_tx, &mut reported) {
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
                        tracing::warn!(%error, delay_ms = delay, "screencapturekit capture restarting");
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

struct AudioSink {
    latest: Arc<Mutex<BeatFrame>>,
    analyzer: Mutex<Analyzer>,
    mono: Mutex<Vec<f32>>,
    last_sample: AtomicU64,
}

impl AudioSink {
    fn ingest(&self, bytes: &[u8], block_align: usize) {
        if block_align < 4 || bytes.len() < block_align {
            return;
        }
        self.last_sample.store(now_ms(), Ordering::Relaxed);
        if system_tap_open() {
            if let Ok(mut tap) = RECORD_TAP.lock() {
                if let Some(samples) = tap.as_mut() {
                    push_frames(samples, bytes, block_align, tap_limit());
                }
            }
        }
        crate::tv::audio::push(bytes, block_align);
        let mut mono = match self.mono.lock() {
            Ok(mono) => mono,
            Err(_) => return,
        };
        mono.clear();
        to_mono(bytes, block_align, &mut mono);
        let mut analyzer = match self.analyzer.lock() {
            Ok(analyzer) => analyzer,
            Err(_) => return,
        };
        for frame in analyzer.push(&mono) {
            if let Ok(mut slot) = self.latest.lock() {
                *slot = frame;
            }
        }
    }
}

struct Handler(Arc<AudioSink>);

impl screencapturekit::prelude::SCStreamOutputTrait for Handler {
    fn did_output_sample_buffer(
        &self,
        sample: screencapturekit::prelude::CMSampleBuffer,
        output_type: screencapturekit::prelude::SCStreamOutputType,
    ) {
        if output_type != screencapturekit::prelude::SCStreamOutputType::Audio {
            return;
        }
        let Some(list) = sample.audio_buffer_list() else {
            return;
        };
        let buffers: Vec<(u32, Vec<u8>)> = list
            .iter()
            .map(|buffer| (buffer.number_channels, buffer.data().to_vec()))
            .collect();
        let interleaved = interleave(&buffers);
        let bytes = bytes_of(&interleaved);
        self.0.ingest(&bytes, block_align(&buffers));
    }
}

pub(crate) fn block_align(buffers: &[(u32, Vec<u8>)]) -> usize {
    let channels: u32 = buffers.iter().map(|(count, _)| *count).sum::<u32>().min(2);
    (channels.max(1) as usize) * 4
}

pub(crate) fn interleave(buffers: &[(u32, Vec<u8>)]) -> Vec<f32> {
    let mut output = Vec::new();
    if buffers.is_empty() {
        return output;
    }
    if buffers.len() == 1 {
        let proper = buffers[0].1.len() / 4;
        for index in 0..proper {
            let offset = index * 4;
            output.push(f32::from_le_bytes([
                buffers[0].1[offset],
                buffers[0].1[offset + 1],
                buffers[0].1[offset + 2],
                buffers[0].1[offset + 3],
            ]));
        }
        return output;
    }
    let frames = buffers
        .iter()
        .map(|(_, data)| data.len() / 4)
        .min()
        .unwrap_or(0);
    for frame in 0..frames {
        for (_, data) in buffers {
            let offset = frame * 4;
            output.push(f32::from_le_bytes([
                data[offset],
                data[offset + 1],
                data[offset + 2],
                data[offset + 3],
            ]));
        }
    }
    output
}

pub(crate) fn bytes_of(samples: &[f32]) -> Vec<u8> {
    samples
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

fn run_capture(
    latest: &Arc<Mutex<BeatFrame>>,
    paused: &Arc<AtomicBool>,
    ready: &std::sync::mpsc::Sender<std::result::Result<(), String>>,
    reported: &mut bool,
) -> Result<()> {
    use screencapturekit::prelude::*;

    let sink = Arc::new(AudioSink {
        latest: latest.clone(),
        analyzer: Mutex::new(Analyzer::new(SAMPLE_RATE)),
        mono: Mutex::new(Vec::with_capacity(4096)),
        last_sample: AtomicU64::new(now_ms()),
    });
    let content = SCShareableContent::get().map_err(|error| {
        AppError::Audio(format!(
            "shareable content: {error:?} (grant Screen Recording to Noxglow in System Settings, Privacy and Security)"
        ))
    })?;
    let displays = content.displays();
    let display = displays
        .first()
        .ok_or_else(|| AppError::Audio("no display available for capture".into()))?;
    let filter = SCContentFilter::create()
        .with_display(display)
        .with_excluding_windows(&[])
        .build()
        .map_err(|error| AppError::Audio(format!("content filter: {error:?}")))?;
    let config = SCStreamConfiguration::new()
        .with_width(16)
        .with_height(16)
        .with_pixel_format(PixelFormat::BGRA)
        .with_captures_audio(true)
        .with_sample_rate(48000)
        .with_channel_count(2);
    let mut stream = SCStream::new(&filter, &config)
        .map_err(|error| AppError::Audio(format!("stream: {error:?}")))?;
    stream
        .add_output_handler(Handler(sink.clone()), SCStreamOutputType::Audio)
        .map_err(|error| AppError::Audio(format!("output handler: {error:?}")))?;
    stream
        .start_capture()
        .map_err(|error| AppError::Audio(format!("start capture: {error:?}")))?;
    if !*reported {
        let _ = ready.send(Ok(()));
        *reported = true;
        tracing::info!("system audio screencapturekit running");
    }
    let mut streaming = true;
    loop {
        let paused_now = paused.load(Ordering::Relaxed);
        match next_step(paused_now, streaming) {
            CaptureStep::Read => {}
            CaptureStep::Pause => {
                std::thread::sleep(std::time::Duration::from_millis(IDLE_POLL_MS));
                if paused.load(Ordering::Relaxed) {
                    let _ = stream.stop_capture();
                    streaming = false;
                    tracing::debug!("screencapturekit capture paused");
                }
                continue;
            }
            CaptureStep::Idle => {
                std::thread::sleep(std::time::Duration::from_millis(IDLE_POLL_MS));
                continue;
            }
            CaptureStep::Resume => {
                stream
                    .start_capture()
                    .map_err(|error| AppError::Audio(format!("resume capture: {error:?}")))?;
                *sink
                    .analyzer
                    .lock()
                    .map_err(|_| AppError::Audio("analyzer lock".into()))? =
                    Analyzer::new(SAMPLE_RATE);
                sink.last_sample.store(now_ms(), Ordering::Relaxed);
                streaming = true;
                tracing::debug!("screencapturekit capture resumed");
            }
        }
        if stalled(
            sink.last_sample.load(Ordering::Relaxed),
            now_ms(),
            streaming,
            paused_now,
        ) {
            let _ = stream.stop_capture();
            return Err(AppError::Audio("capture stream stalled".into()));
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interleave_single_buffer_passes_through() {
        let data: Vec<u8> = [0.5f32, -0.5f32]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        let output = interleave(&[(2, data)]);
        assert_eq!(output, vec![0.5, -0.5]);
    }

    #[test]
    fn interleave_planar_becomes_stereo() {
        let left: Vec<u8> = [1.0f32, 0.0f32]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        let right: Vec<u8> = [-1.0f32, 0.5f32]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        let output = interleave(&[(1, left), (1, right)]);
        assert_eq!(output, vec![1.0, -1.0, 0.0, 0.5]);
    }

    #[test]
    fn interleave_empty_is_empty() {
        assert!(interleave(&[]).is_empty());
    }

    #[test]
    fn the_block_align_follows_the_stream_channels() {
        assert_eq!(block_align(&[]), 4);
        assert_eq!(block_align(&[(1, Vec::new())]), 4);
        assert_eq!(block_align(&[(2, Vec::new())]), 8);
        assert_eq!(block_align(&[(1, Vec::new()), (1, Vec::new())]), 8);
        assert_eq!(block_align(&[(6, Vec::new())]), 8);
    }

    #[test]
    fn bytes_roundtrip() {
        let samples = vec![0.25, -0.25, 1.0];
        assert_eq!(
            bytes_of(&samples),
            samples
                .iter()
                .flat_map(|value| value.to_le_bytes())
                .collect::<Vec<u8>>()
        );
    }
}
