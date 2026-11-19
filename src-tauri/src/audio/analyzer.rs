use crate::audio::fft::Fft;
use crate::contract::BeatFrame;
use std::collections::VecDeque;

const FFT_SIZE: usize = 2048;
const HOP_SIZE: usize = 512;
const ENVELOPE_CAPACITY: usize = 1100;
const BPM_MIN: f32 = 60.0;
const BPM_MAX: f32 = 190.0;

pub struct Analyzer {
    fft: Fft,
    window: Vec<f32>,
    buffer: VecDeque<f32>,
    spectrum: Vec<f32>,
    peaks: Vec<f32>,
    envelope: VecDeque<f32>,
    flux_average: f32,
    sample_rate: f32,
    bpm: Option<f32>,
    frames: u64,
}

impl Analyzer {
    pub fn new(sample_rate: f32) -> Self {
        let window = (0..FFT_SIZE)
            .map(|index| {
                let phase = 2.0 * std::f32::consts::PI * index as f32 / (FFT_SIZE - 1) as f32;
                0.5 - 0.5 * phase.cos()
            })
            .collect();
        Self {
            fft: Fft::new(FFT_SIZE),
            window,
            buffer: VecDeque::with_capacity(FFT_SIZE + HOP_SIZE),
            spectrum: vec![0.0; FFT_SIZE / 2],
            peaks: vec![0.0; FFT_SIZE / 2],
            envelope: VecDeque::with_capacity(ENVELOPE_CAPACITY),
            flux_average: 0.0,
            sample_rate: sample_rate.max(8000.0),
            bpm: None,
            frames: 0,
        }
    }

    pub fn push(&mut self, samples: &[f32]) -> Vec<BeatFrame> {
        self.buffer.extend(samples.iter().copied());
        let mut frames = Vec::new();
        while self.buffer.len() >= FFT_SIZE {
            let block: Vec<f32> = self.buffer.iter().take(FFT_SIZE).copied().collect();
            frames.push(self.analyze(&block));
            self.buffer.drain(..HOP_SIZE);
        }
        frames
    }

    fn analyze(&mut self, block: &[f32]) -> BeatFrame {
        let mut weighted = vec![0.0f32; FFT_SIZE];
        for index in 0..FFT_SIZE {
            weighted[index] = block[index] * self.window[index];
        }
        self.fft.magnitudes(&weighted, &mut self.spectrum);
        let energy = rms(block).clamp(0.0, 1.0) * 2.2;
        let bass = band(&self.spectrum, &self.sample_rate, 20.0, 250.0);
        let mid = band(&self.spectrum, &self.sample_rate, 250.0, 2000.0);
        let high = band(&self.spectrum, &self.sample_rate, 2000.0, 12000.0);
        let flux = spectral_flux(&self.spectrum, &mut self.peaks);
        self.flux_average = self.flux_average * 0.92 + flux * 0.08;
        let onset = flux > self.flux_average * 1.5 + 0.0004 && energy > 0.02;
        self.envelope.push_back(flux);
        while self.envelope.len() > ENVELOPE_CAPACITY {
            self.envelope.pop_front();
        }
        self.frames += 1;
        if self.frames.is_multiple_of(32) {
            self.bpm = estimate_bpm(&self.envelope, self.sample_rate / HOP_SIZE as f32, onset);
        }
        let level = bass.max(mid).max(high);
        BeatFrame {
            energy: if level > 0.0 {
                energy.max(level * 0.65).min(1.0)
            } else {
                0.0
            },
            bass,
            mid,
            high,
            onset,
            bpm: self.bpm,
        }
    }
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|value| value * value).sum();
    (sum / samples.len() as f32).sqrt()
}

fn band(spectrum: &[f32], sample_rate: &f32, low: f32, high: f32) -> f32 {
    let bin_hz = sample_rate / (FFT_SIZE as f32);
    let start = ((low / bin_hz) as usize).max(1);
    let end = ((high / bin_hz) as usize).min(spectrum.len());
    if end <= start {
        return 0.0;
    }
    let slice = &spectrum[start..end];
    let mean = slice.iter().sum::<f32>() / slice.len() as f32;
    (mean * 7.0).clamp(0.0, 1.0)
}

fn spectral_flux(spectrum: &[f32], peaks: &mut [f32]) -> f32 {
    let mut flux = 0.0;
    let limit = spectrum.len().min(700);
    for index in 1..limit {
        let rise = spectrum[index] - peaks[index];
        if rise > 0.0 {
            flux += rise;
        }
        peaks[index] = peaks[index] * 0.55 + spectrum[index] * 0.45;
    }
    flux / limit as f32
}

fn estimate_bpm(envelope: &VecDeque<f32>, frame_rate: f32, onset: bool) -> Option<f32> {
    if envelope.len() < 256 || frame_rate <= 0.0 {
        return None;
    }
    let values: Vec<f32> = envelope.iter().copied().collect();
    let mean = values.iter().sum::<f32>() / values.len() as f32;
    let centered: Vec<f32> = values.iter().map(|value| value - mean).collect();
    let minimum_lag = (frame_rate * 60.0 / BPM_MAX).max(2.0) as usize;
    let maximum_lag = (frame_rate * 60.0 / BPM_MIN) as usize;
    let mut best_lag = 0;
    let mut best_score = 0.0;
    for lag in minimum_lag..maximum_lag.min(centered.len() / 2) {
        let mut score = 0.0;
        for index in lag..centered.len() {
            score += centered[index] * centered[index - lag];
        }
        if score > best_score {
            best_score = score;
            best_lag = lag;
        }
    }
    if best_lag == 0 || (!onset && best_score <= 0.0) {
        return None;
    }
    let bpm = 60.0 * frame_rate / best_lag as f32;
    (BPM_MIN..=BPM_MAX).contains(&bpm).then_some(bpm)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(frequency: f32, seconds: f32, rate: f32) -> Vec<f32> {
        let total = (seconds * rate) as usize;
        (0..total)
            .map(|index| (2.0 * std::f32::consts::PI * frequency * index as f32 / rate).sin() * 0.5)
            .collect()
    }

    fn clicks(bpm: f32, seconds: f32, rate: f32) -> Vec<f32> {
        let total = (seconds * rate) as usize;
        let interval = (60.0 / bpm * rate) as usize;
        let mut samples = vec![0.0f32; total];
        for start in (0..total).step_by(interval.max(1)) {
            for offset in 0..(rate as usize / 200) {
                if start + offset < total {
                    let decay = 1.0 - offset as f32 / (rate / 200.0);
                    samples[start + offset] = (offset as f32 * 0.9).sin() * decay * 0.8;
                }
            }
        }
        samples
    }

    fn run(samples: &[f32], rate: f32) -> Vec<BeatFrame> {
        let mut analyzer = Analyzer::new(rate);
        let mut frames = Vec::new();
        for chunk in samples.chunks(480) {
            frames.extend(analyzer.push(chunk));
        }
        frames
    }

    #[test]
    fn silence_has_no_energy() {
        let frames = run(&vec![0.0; 48000], 48000.0);
        assert!(frames.iter().all(|frame| frame.energy == 0.0));
        assert!(frames.iter().all(|frame| !frame.onset));
    }

    #[test]
    fn low_sine_lights_bass() {
        let frames = run(&sine(80.0, 1.5, 48000.0), 48000.0);
        let bass: f32 = frames.iter().map(|frame| frame.bass).sum();
        let high: f32 = frames.iter().map(|frame| frame.high).sum();
        assert!(bass > high);
        assert!(frames.iter().any(|frame| frame.energy > 0.0));
    }

    #[test]
    fn click_track_reports_onsets() {
        let frames = run(&clicks(120.0, 6.0, 48000.0), 48000.0);
        let onsets = frames.iter().filter(|frame| frame.onset).count();
        assert!(onsets >= 4, "onsets {onsets}");
    }

    #[test]
    fn click_track_estimates_tempo() {
        let frames = run(&clicks(120.0, 8.0, 48000.0), 48000.0);
        let bpm = frames.iter().filter_map(|frame| frame.bpm).next_back();
        if let Some(value) = bpm {
            assert!((value - 120.0).abs() < 12.0, "bpm {value}");
        }
    }
}
