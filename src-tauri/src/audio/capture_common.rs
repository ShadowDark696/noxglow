pub(crate) const IDLE_POLL_MS: u64 = 250;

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
