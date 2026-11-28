use crate::contract::TrackAnalysis;
use crate::error::{AppError, Result};
use std::io::Cursor;
use std::path::Path;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::default::{get_codecs, get_probe};
use tokio_util::sync::CancellationToken;

const FRAME: usize = 1024;
const HOP: usize = 512;
const MIN_BPM: f32 = 60.0;
const MAX_BPM: f32 = 180.0;
const MIN_SAMPLES: usize = 1_024;

pub fn analyze_file(path: &Path, token: &CancellationToken) -> Result<TrackAnalysis> {
    if !path.is_file() {
        return Err(AppError::InvalidInput("audio file not found".into()));
    }
    let bytes = std::fs::read(path)?;
    analyze_bytes(
        &bytes,
        path.extension().and_then(|value| value.to_str()),
        token,
    )
}

pub fn analyze_bytes(
    bytes: &[u8],
    extension: Option<&str>,
    token: &CancellationToken,
) -> Result<TrackAnalysis> {
    let (samples, rate) = decode(bytes, extension, token)?;
    if samples.len() < MIN_SAMPLES {
        return Err(AppError::InvalidInput(
            "audio is too short to analyze".into(),
        ));
    }
    Ok(analyze_samples(&samples, rate))
}

fn decode(
    bytes: &[u8],
    extension: Option<&str>,
    token: &CancellationToken,
) -> Result<(Vec<f32>, u32)> {
    let source = MediaSourceStream::new(Box::new(Cursor::new(bytes.to_vec())), Default::default());
    let mut hint = Hint::new();
    if let Some(extension) = extension {
        hint.with_extension(extension);
    }
    let probed = get_probe()
        .format(
            &hint,
            source,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|error| AppError::Message(format!("unsupported audio: {error}")))?;
    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|track| track.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| AppError::InvalidInput("no decodable audio track".into()))?;
    let track_id = track.id;
    let rate = track.codec_params.sample_rate.unwrap_or(44_100);
    let mut decoder = get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|error| AppError::Message(format!("unsupported codec: {error}")))?;
    let mut samples = Vec::new();
    loop {
        if token.is_cancelled() {
            return Err(AppError::Message("audio analysis cancelled".into()));
        }
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(SymphoniaError::IoError(error))
                if error.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(SymphoniaError::ResetRequired) => break,
            Err(error) => return Err(AppError::Message(format!("audio read failed: {error}"))),
        };
        if packet.track_id() != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                let channels = spec.channels.count().max(1);
                let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
                buffer.copy_interleaved_ref(decoded);
                for frame in buffer.samples().chunks(channels) {
                    let sum: f32 = frame.iter().sum();
                    samples.push(sum / channels as f32);
                }
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(error) => return Err(AppError::Message(format!("audio decode failed: {error}"))),
        }
    }
    Ok((samples, rate))
}

fn frames(samples: &[f32]) -> Vec<f32> {
    let mut windows = Vec::new();
    if samples.len() < FRAME {
        return windows;
    }
    let mut start = 0;
    while start + FRAME <= samples.len() {
        let window = &samples[start..start + FRAME];
        let energy: f32 = window.iter().map(|value| value * value).sum::<f32>() / FRAME as f32;
        windows.push(energy.sqrt());
        start += HOP;
    }
    windows
}

fn onset_envelope(samples: &[f32]) -> Vec<f32> {
    let energy = frames(samples);
    energy
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).max(0.0))
        .collect()
}

pub fn estimate_bpm(samples: &[f32], rate: u32) -> Option<f32> {
    let envelope = onset_envelope(samples);
    if envelope.len() < 8 {
        return None;
    }
    let frame_rate = rate as f32 / HOP as f32;
    let min_lag = ((60.0 / MAX_BPM) * frame_rate).floor().max(1.0) as usize;
    let max_lag = ((60.0 / MIN_BPM) * frame_rate).ceil() as usize;
    let mut best: Option<(f32, usize)> = None;
    for lag in min_lag..=max_lag.min(envelope.len().saturating_sub(1)) {
        let mut score = 0.0;
        let mut count = 0;
        for index in 0..envelope.len().saturating_sub(lag) {
            score += envelope[index] * envelope[index + lag];
            count += 1;
        }
        if count == 0 {
            continue;
        }
        let average = score / count as f32;
        if best.map(|(value, _)| average > value).unwrap_or(true) {
            best = Some((average, lag));
        }
    }
    let (score, lag) = best?;
    if score <= f32::EPSILON {
        return None;
    }
    let mut bpm = 60.0 * frame_rate / lag as f32;
    while bpm > MAX_BPM {
        bpm /= 2.0;
    }
    while bpm < MIN_BPM {
        bpm *= 2.0;
    }
    Some((bpm * 10.0).round() / 10.0)
}

pub fn energy_per_second(samples: &[f32], rate: u32) -> Vec<f32> {
    if rate == 0 {
        return Vec::new();
    }
    let bucket = rate as usize;
    samples
        .chunks(bucket)
        .map(|chunk| {
            let sum: f32 = chunk.iter().map(|value| value * value).sum::<f32>();
            ((sum / chunk.len().max(1) as f32).sqrt() * 100.0)
                .min(100.0)
                .round()
                / 100.0
        })
        .collect()
}

pub fn analyze_samples(samples: &[f32], rate: u32) -> TrackAnalysis {
    TrackAnalysis {
        bpm: estimate_bpm(samples, rate),
        energy: energy_per_second(samples, rate),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(seconds: f32, bpm: f32) -> Vec<u8> {
        let rate = 44_100u32;
        let total = (seconds * rate as f32) as usize;
        let interval = (rate as f32 * 60.0 / bpm) as usize;
        let mut samples = vec![0i16; total];
        for beat in 0..(total / interval.max(1)) {
            let start = beat * interval;
            for offset in 0..220 {
                if start + offset < total {
                    let envelope = 1.0 - offset as f32 / 220.0;
                    samples[start + offset] = (envelope * 30_000.0) as i16;
                }
            }
        }
        let data_len = (samples.len() * 2) as u32;
        let mut bytes = Vec::with_capacity(44 + data_len as usize);
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&rate.to_le_bytes());
        bytes.extend_from_slice(&(rate * 2).to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_len.to_le_bytes());
        for sample in samples {
            bytes.extend_from_slice(&sample.to_le_bytes());
        }
        bytes
    }

    fn decoded(wav: &[u8]) -> (Vec<f32>, u32) {
        let token = CancellationToken::new();
        decode(wav, Some("wav"), &token).expect("decode")
    }

    #[test]
    fn detects_120_bpm() {
        let (samples, rate) = decoded(&wav(12.0, 120.0));
        let bpm = estimate_bpm(&samples, rate).expect("bpm");
        assert!((bpm - 120.0).abs() < 6.0, "got {bpm}");
    }

    #[test]
    fn energy_has_one_value_per_second() {
        let (samples, rate) = decoded(&wav(4.0, 120.0));
        let energy = energy_per_second(&samples, rate);
        assert_eq!(energy.len(), 4);
        assert!(energy.iter().all(|value| (0.0..=1.0).contains(value)));
    }

    #[test]
    fn silence_has_no_bpm() {
        let silent = vec![0.0f32; 44_100];
        assert_eq!(estimate_bpm(&silent, 44_100), None);
    }

    #[test]
    fn corrupt_audio_is_a_typed_error() {
        let token = CancellationToken::new();
        let error =
            analyze_bytes(b"not audio at all", Some("mp3"), &token).expect_err("corrupt audio");
        assert_eq!(error.code(), "message");
    }

    #[test]
    fn cancelled_job_stops() {
        let token = CancellationToken::new();
        token.cancel();
        let error = analyze_bytes(&wav(3.0, 120.0), Some("wav"), &token).expect_err("cancelled");
        assert!(error.to_string().contains("cancelled"));
    }

    fn fixture(name: &str) -> Vec<u8> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name);
        std::fs::read(path).expect("fixture")
    }

    fn analyze_fixture(name: &str, extension: &str) -> TrackAnalysis {
        let token = CancellationToken::new();
        analyze_bytes(&fixture(name), Some(extension), &token).expect("analysis")
    }

    #[test]
    fn reads_a_cbr_mp3_without_a_duration_header() {
        let analysis = analyze_fixture("tone-cbr.mp3", "mp3");
        let bpm = analysis.bpm.expect("bpm");
        assert!(bpm > 55.0 && bpm < 185.0, "got {bpm}");
        assert!(analysis.energy.len() >= 5);
    }

    #[test]
    fn reads_a_vbr_mp3() {
        let analysis = analyze_fixture("tone-vbr.mp3", "mp3");
        assert!(analysis.bpm.is_some());
        assert!(!analysis.energy.is_empty());
    }

    #[test]
    fn reads_an_aac_file_in_mp4() {
        let analysis = analyze_fixture("tone-aac.m4a", "m4a");
        assert!(!analysis.energy.is_empty());
    }

    #[test]
    fn reads_a_raw_aac_stream() {
        let analysis = analyze_fixture("tone-aac.aac", "aac");
        assert!(!analysis.energy.is_empty());
    }

    #[test]
    fn short_audio_is_rejected() {
        let token = CancellationToken::new();
        let error =
            analyze_bytes(&wav(0.005, 120.0), Some("wav"), &token).expect_err("short audio");
        assert_eq!(error.code(), "invalid-input");
    }
}
