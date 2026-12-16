use super::{Auth, Tv};
use axum::body::{Body, Bytes};
use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use futures_util::stream::{self, StreamExt};
use std::convert::Infallible;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use tokio::sync::mpsc;

const SAMPLE_RATE: u32 = 48000;
const CHANNELS: u16 = 2;
const QUEUE: usize = 96;

static LISTENERS: Mutex<Vec<mpsc::Sender<Bytes>>> = Mutex::new(Vec::new());
static COUNT: AtomicUsize = AtomicUsize::new(0);

pub fn is_listening() -> bool {
    COUNT.load(Ordering::Relaxed) > 0
}

pub fn push(bytes: &[u8], block_align: usize) {
    if !is_listening() || block_align < 4 {
        return;
    }
    let chunk = Bytes::from(to_pcm16(bytes, block_align));
    if let Ok(mut listeners) = LISTENERS.lock() {
        listeners.retain(|sender| match sender.try_send(chunk.clone()) {
            Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => true,
            Err(mpsc::error::TrySendError::Closed(_)) => false,
        });
        COUNT.store(listeners.len(), Ordering::Relaxed);
    }
}

fn to_pcm16(bytes: &[u8], block_align: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() / block_align * 4);
    for frame in bytes.chunks_exact(block_align) {
        let left = f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
        let right = if block_align >= 8 {
            f32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]])
        } else {
            left
        };
        for sample in [left, right] {
            let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
    out
}

fn wav_header() -> Vec<u8> {
    let block = CHANNELS * 2;
    let mut header = Vec::with_capacity(44);
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(&u32::MAX.to_le_bytes());
    header.extend_from_slice(b"WAVEfmt ");
    header.extend_from_slice(&16u32.to_le_bytes());
    header.extend_from_slice(&1u16.to_le_bytes());
    header.extend_from_slice(&CHANNELS.to_le_bytes());
    header.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    header.extend_from_slice(&(SAMPLE_RATE * block as u32).to_le_bytes());
    header.extend_from_slice(&block.to_le_bytes());
    header.extend_from_slice(&16u16.to_le_bytes());
    header.extend_from_slice(b"data");
    header.extend_from_slice(&(u32::MAX - 36).to_le_bytes());
    header
}

pub(super) async fn stream(State(tv): State<Tv>, Query(auth): Query<Auth>) -> Response {
    if !tv.allows(auth.token.as_deref()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let (sender, receiver) = mpsc::channel::<Bytes>(QUEUE);
    if let Ok(mut listeners) = LISTENERS.lock() {
        listeners.push(sender);
        COUNT.store(listeners.len(), Ordering::Relaxed);
    }
    let live = stream::unfold(receiver, |mut receiver| async move {
        receiver.recv().await.map(|chunk| (chunk, receiver))
    });
    let body = stream::once(async { Bytes::from(wav_header()) })
        .chain(live)
        .map(Ok::<Bytes, Infallible>);
    (
        [
            (header::CONTENT_TYPE, "audio/wav"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        Body::from_stream(body),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(pcm: &[u8], index: usize) -> i16 {
        i16::from_le_bytes([pcm[index * 2], pcm[index * 2 + 1]])
    }

    #[test]
    fn header_describes_stereo_pcm16() {
        let header = wav_header();
        assert_eq!(header.len(), 44);
        assert_eq!(&header[22..24], &2u16.to_le_bytes());
        assert_eq!(&header[34..36], &16u16.to_le_bytes());
    }

    #[test]
    fn the_header_announces_the_format_it_streams() {
        let header = wav_header();
        assert_eq!(&header[0..4], b"RIFF");
        assert_eq!(&header[8..16], b"WAVEfmt ");
        assert_eq!(&header[16..20], &16u32.to_le_bytes());
        assert_eq!(&header[20..22], &1u16.to_le_bytes());
        assert_eq!(&header[24..28], &SAMPLE_RATE.to_le_bytes());
        assert_eq!(&header[28..32], &(SAMPLE_RATE * 4).to_le_bytes());
        assert_eq!(&header[32..34], &4u16.to_le_bytes());
        assert_eq!(&header[36..40], b"data");
    }

    #[test]
    fn float_frames_become_clamped_pcm16() {
        let mut frame = Vec::new();
        frame.extend_from_slice(&2.0f32.to_le_bytes());
        frame.extend_from_slice(&(-1.0f32).to_le_bytes());
        let pcm = to_pcm16(&frame, 8);
        assert_eq!(
            pcm,
            [i16::MAX.to_le_bytes(), (-i16::MAX).to_le_bytes()].concat()
        );
    }

    #[test]
    fn a_mono_frame_is_copied_to_both_sides() {
        let pcm = to_pcm16(&0.5f32.to_le_bytes(), 4);
        assert_eq!(sample(&pcm, 0), sample(&pcm, 1));
        assert_eq!(sample(&pcm, 0), (0.5 * i16::MAX as f32) as i16);
    }

    #[test]
    fn a_cut_frame_is_never_half_sent() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0.1f32.to_le_bytes());
        bytes.extend_from_slice(&0.2f32.to_le_bytes());
        bytes.extend_from_slice(&0.3f32.to_le_bytes());
        assert_eq!(to_pcm16(&bytes, 8).len(), 4);
    }

    #[test]
    fn silence_stays_silent() {
        let pcm = to_pcm16(&[0u8; 16], 8);
        assert!(pcm.iter().all(|byte| *byte == 0));
        assert_eq!(pcm.len(), 8);
    }

    #[test]
    fn nothing_is_sent_without_a_listener() {
        assert!(!is_listening());
        push(&[0u8; 64], 8);
        assert!(!is_listening());
    }

    #[test]
    fn a_frame_too_small_to_read_is_skipped() {
        push(&[0u8; 64], 2);
        assert!(!is_listening());
    }
}
