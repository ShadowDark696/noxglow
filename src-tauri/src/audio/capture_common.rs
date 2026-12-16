pub(crate) const IDLE_POLL_MS: u64 = 250;
pub(crate) const RESTART_BASE_MS: u64 = 2000;
pub(crate) const RESTART_MAX_MS: u64 = 30000;
pub(crate) const HEALTHY_RUN_MS: u64 = 30000;
pub(crate) const STALL_LIMIT_MS: u64 = 5000;

pub(crate) fn now_ms() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or(0)
}

pub(crate) fn restart_delay_ms(failures: u32) -> u64 {
    let shift = failures.min(4);
    (RESTART_BASE_MS << shift).min(RESTART_MAX_MS)
}

pub(crate) fn run_was_healthy(uptime_ms: u64) -> bool {
    uptime_ms >= HEALTHY_RUN_MS
}

#[derive(Default)]
pub(crate) struct Backoff {
    failures: u32,
}

impl Backoff {
    pub(crate) fn delay_ms(&mut self, uptime_ms: u64) -> u64 {
        if run_was_healthy(uptime_ms) {
            self.failures = 0;
        }
        let delay = restart_delay_ms(self.failures);
        self.failures = self.failures.saturating_add(1);
        delay
    }
}

pub(crate) fn stalled(last_sample_ms: u64, now_ms: u64, streaming: bool, paused: bool) -> bool {
    streaming && !paused && now_ms.saturating_sub(last_sample_ms) >= STALL_LIMIT_MS
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn usable_bytes(read: usize, block_align: usize) -> usize {
    if block_align == 0 {
        return 0;
    }
    read - (read % block_align)
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum CaptureStep {
    Read,
    Resume,
    Pause,
    Idle,
}

pub(crate) fn next_step(paused: bool, streaming: bool) -> CaptureStep {
    match (paused, streaming) {
        (false, true) => CaptureStep::Read,
        (false, false) => CaptureStep::Resume,
        (true, true) => CaptureStep::Pause,
        (true, false) => CaptureStep::Idle,
    }
}

pub(crate) fn push_frames(
    samples: &mut Vec<f32>,
    bytes: &[u8],
    block_align: usize,
    tap_limit: usize,
) {
    if samples.len() >= tap_limit || block_align < 4 {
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

pub(crate) fn to_mono(bytes: &[u8], block_align: usize, out: &mut Vec<f32>) {
    if block_align < 4 {
        return;
    }
    for frame in bytes.chunks_exact(block_align) {
        let left = f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
        if block_align >= 8 {
            let right = f32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]]);
            out.push((left + right) * 0.5);
        } else {
            out.push(left);
        }
    }
}

#[cfg(test)]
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

    #[test]
    fn push_frames_keeps_stereo_interleaved() {
        let mut samples = Vec::new();
        let bytes: Vec<u8> = [1.0f32, -1.0f32, 0.5f32, -0.5f32]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        push_frames(&mut samples, &bytes, 8, 1024);
        assert_eq!(samples, vec![1.0, -1.0, 0.5, -0.5]);
    }

    #[test]
    fn push_frames_duplicates_mono() {
        let mut samples = Vec::new();
        let bytes: Vec<u8> = [0.25f32, -0.25f32]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        push_frames(&mut samples, &bytes, 4, 1024);
        assert_eq!(samples, vec![0.25, 0.25, -0.25, -0.25]);
    }

    #[test]
    fn push_frames_ignores_partial_and_zero_align() {
        let mut samples = Vec::new();
        push_frames(&mut samples, &[1, 2, 3], 8, 1024);
        push_frames(&mut samples, &[1, 2, 3, 4], 0, 1024);
        assert!(samples.is_empty());
    }

    #[test]
    fn push_frames_respects_tap_limit() {
        let mut samples = vec![0.0f32; 4];
        let bytes: Vec<u8> = vec![0u8; 8];
        push_frames(&mut samples, &bytes, 8, 4);
        assert_eq!(samples.len(), 4);
    }

    #[test]
    fn restarts_back_off_until_the_cap() {
        assert_eq!(restart_delay_ms(0), 2000);
        assert_eq!(restart_delay_ms(1), 4000);
        assert_eq!(restart_delay_ms(2), 8000);
        assert_eq!(restart_delay_ms(3), 16000);
        assert_eq!(restart_delay_ms(4), 30000);
        assert_eq!(restart_delay_ms(9), 30000);
        assert_eq!(restart_delay_ms(u32::MAX), 30000);
    }

    #[test]
    fn only_a_long_run_resets_the_backoff() {
        assert!(!run_was_healthy(0));
        assert!(!run_was_healthy(29_999));
        assert!(run_was_healthy(30_000));
        assert!(run_was_healthy(120_000));
    }

    #[test]
    fn backoff_climbs_to_thirty_seconds_and_stays_there() {
        let mut backoff = Backoff::default();
        let delays: Vec<u64> = (0..7).map(|_| backoff.delay_ms(1_000)).collect();
        assert_eq!(delays, vec![2000, 4000, 8000, 16000, 30000, 30000, 30000]);
    }

    #[test]
    fn a_healthy_run_resets_the_backoff() {
        let mut backoff = Backoff::default();
        for _ in 0..5 {
            backoff.delay_ms(1_000);
        }
        assert_eq!(backoff.delay_ms(30_000), 2000);
        assert_eq!(backoff.delay_ms(1_000), 4000);
    }

    #[test]
    fn a_quiet_stream_while_playing_counts_as_stalled() {
        assert!(!stalled(1_000, 5_999, true, false));
        assert!(stalled(1_000, 6_000, true, false));
        assert!(!stalled(1_000, 60_000, true, true));
        assert!(!stalled(1_000, 60_000, false, false));
    }

    #[test]
    fn a_clock_that_goes_backwards_is_not_a_stall() {
        assert!(!stalled(9_000, 1_000, true, false));
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn partial_frames_and_partial_reads_are_cut() {
        assert_eq!(usable_bytes(8192, 8), 8192);
        assert_eq!(usable_bytes(8195, 8), 8192);
        assert_eq!(usable_bytes(7, 8), 0);
        assert_eq!(usable_bytes(100, 0), 0);
    }

    #[test]
    #[ignore = "benchmark, run with --ignored --nocapture"]
    fn measure_capture_core_cost() {
        use crate::audio::analyzer::Analyzer;
        use std::time::Instant;

        const FRAMES: usize = 1024;
        const BLOCK_ALIGN: usize = 8;
        const SECONDS: usize = 120;

        let blocks = 48_000 * SECONDS / FRAMES;
        let frames: Vec<u8> = (0..FRAMES * 2)
            .flat_map(|index| {
                let value = ((index % 97) as f32 / 97.0) * 0.5 - 0.25;
                value.to_le_bytes()
            })
            .collect();
        let mut analyzer = Analyzer::new(48000.0);
        let mut mono: Vec<f32> = Vec::with_capacity(FRAMES);
        let mut samples: Vec<f32> = Vec::new();
        let mut frames_out = 0usize;

        let start = Instant::now();
        for _ in 0..blocks {
            samples.clear();
            push_frames(&mut samples, &frames, BLOCK_ALIGN, usize::MAX);
            mono.clear();
            to_mono(&frames, BLOCK_ALIGN, &mut mono);
            frames_out += analyzer.push(&mono).len();
        }
        let elapsed = start.elapsed();
        let seconds = elapsed.as_secs_f64();
        let per_block = seconds * 1e6 / blocks as f64;
        let cpu = seconds / SECONDS as f64 * 100.0;
        println!(
            "core cost: {blocks} blocks of {FRAMES} frames, {seconds:.3} s wall, {per_block:.1} us per block, {cpu:.3} percent of one core for {SECONDS} s of audio, {frames_out} beat frames"
        );

        let start = Instant::now();
        let mut iterations = 0usize;
        while start.elapsed().as_secs_f64() < 0.5 {
            if next_step(true, false) == CaptureStep::Read {
                iterations += 1;
            }
            iterations += 1;
        }
        println!("idle decision: {iterations} polls in 0.5 s of a busy loop");
    }

    #[test]
    fn to_mono_averages_channels() {
        let bytes: Vec<u8> = [1.0f32, 0.0f32, -0.5f32, 0.5f32]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        let mut mono = Vec::new();
        to_mono(&bytes, 8, &mut mono);
        assert_eq!(mono, vec![0.5, 0.0]);
    }

    #[test]
    fn to_mono_copies_mono() {
        let bytes: Vec<u8> = [0.75f32]
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        let mut mono = Vec::new();
        to_mono(&bytes, 4, &mut mono);
        assert_eq!(mono, vec![0.75]);
    }
}
