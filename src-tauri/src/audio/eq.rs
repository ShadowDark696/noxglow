use crate::contract::{EffectPreset, EffectsSettings};
use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

pub const BANDS: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];
const Q: f32 = 1.1;

const ORIGINAL: [f64; 10] = [0.0; 10];
const BASS_BOOST: [f64; 10] = [7.0, 6.0, 5.0, 3.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
const TREBLE: [f64; 10] = [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 3.0, 5.0, 6.0, 7.0];
const VOCAL: [f64; 10] = [-2.0, -2.0, -1.0, 1.0, 3.0, 4.0, 4.0, 3.0, 1.0, 0.0];
const ACOUSTIC: [f64; 10] = [3.0, 3.0, 2.0, 1.0, 1.0, 1.0, 2.0, 3.0, 3.0, 2.0];
const ELECTRONIC: [f64; 10] = [5.0, 4.0, 1.0, 0.0, -2.0, 1.0, 1.0, 2.0, 4.0, 5.0];
const HIP_HOP: [f64; 10] = [6.0, 5.0, 2.0, 3.0, -1.0, -1.0, 1.0, 0.0, 2.0, 3.0];
const POP: [f64; 10] = [-1.0, 0.0, 2.0, 4.0, 5.0, 4.0, 2.0, 0.0, -1.0, -1.0];
const ROCK: [f64; 10] = [5.0, 4.0, 3.0, 1.0, -1.0, -1.0, 1.0, 3.0, 4.0, 5.0];
const LATE_NIGHT: [f64; 10] = [3.0, 2.0, 1.0, 0.0, -1.0, -2.0, -2.0, -3.0, -4.0, -5.0];
const NEXT_ROOM: [f64; 10] = [2.0, 2.0, 1.0, 0.0, -3.0, -8.0, -14.0, -20.0, -24.0, -24.0];

pub fn gains_for(preset: EffectPreset, custom: &[f64]) -> [f64; 10] {
    match preset {
        EffectPreset::Original => ORIGINAL,
        EffectPreset::BassBoost => BASS_BOOST,
        EffectPreset::Treble => TREBLE,
        EffectPreset::Vocal => VOCAL,
        EffectPreset::Acoustic => ACOUSTIC,
        EffectPreset::Electronic => ELECTRONIC,
        EffectPreset::HipHop => HIP_HOP,
        EffectPreset::Pop => POP,
        EffectPreset::Rock => ROCK,
        EffectPreset::LateNight => LATE_NIGHT,
        EffectPreset::NextRoom => NEXT_ROOM,
        EffectPreset::Custom => {
            let mut gains = ORIGINAL;
            for (slot, value) in gains.iter_mut().zip(custom.iter()) {
                *slot = value.clamp(-24.0, 24.0);
            }
            gains
        }
        EffectPreset::Nightcore
        | EffectPreset::Slowed
        | EffectPreset::EightD
        | EffectPreset::WideStereo
        | EffectPreset::Echo => ORIGINAL,
    }
}

pub fn gains_from_settings(effects: &EffectsSettings) -> [f64; 10] {
    gains_for(effects.preset, &effects.gains)
}

#[derive(Debug, Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn peaking(rate: f32, freq: f32, db: f32) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w0 = std::f32::consts::TAU * freq / rate;
        let cos = w0.cos();
        let alpha = w0.sin() / (2.0 * Q);
        Self::normalized(
            (1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a),
            (1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a),
        )
    }

    fn shelf(rate: f32, freq: f32, db: f32, high: bool) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w0 = std::f32::consts::TAU * freq / rate;
        let cos = w0.cos();
        let alpha = w0.sin() / 2.0 * std::f32::consts::SQRT_2;
        let sqrt = a.sqrt();
        if high {
            Self::normalized(
                (
                    a * ((a + 1.0) + (a - 1.0) * cos + 2.0 * sqrt * alpha),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
                    a * ((a + 1.0) + (a - 1.0) * cos - 2.0 * sqrt * alpha),
                ),
                (
                    (a + 1.0) - (a - 1.0) * cos + 2.0 * sqrt * alpha,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos),
                    (a + 1.0) - (a - 1.0) * cos - 2.0 * sqrt * alpha,
                ),
            )
        } else {
            Self::normalized(
                (
                    a * ((a + 1.0) - (a - 1.0) * cos + 2.0 * sqrt * alpha),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
                    a * ((a + 1.0) - (a - 1.0) * cos - 2.0 * sqrt * alpha),
                ),
                (
                    (a + 1.0) + (a - 1.0) * cos + 2.0 * sqrt * alpha,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos),
                    (a + 1.0) + (a - 1.0) * cos - 2.0 * sqrt * alpha,
                ),
            )
        }
    }

    fn normalized(b: (f32, f32, f32), a: (f32, f32, f32)) -> Self {
        if a.0.abs() < f32::EPSILON {
            return Self::default();
        }
        Self {
            b0: b.0 / a.0,
            b1: b.1 / a.0,
            b2: b.2 / a.0,
            a1: a.1 / a.0,
            a2: a.2 / a.0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn process(&mut self, sample: f32) -> f32 {
        let out = self.b0 * sample + self.z1;
        self.z1 = self.b1 * sample - self.a1 * out + self.z2;
        self.z2 = self.b2 * sample - self.a2 * out;
        out
    }

    fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }

    #[cfg(test)]
    fn magnitude_at(&self, rate: f32, freq: f32) -> f32 {
        let w = std::f32::consts::TAU * freq / rate;
        let (sin1, cos1) = (w.sin(), w.cos());
        let (sin2, cos2) = ((2.0 * w).sin(), (2.0 * w).cos());
        let num_re = self.b0 + self.b1 * cos1 + self.b2 * cos2;
        let num_im = -(self.b1 * sin1 + self.b2 * sin2);
        let den_re = 1.0 + self.a1 * cos1 + self.a2 * cos2;
        let den_im = -(self.a1 * sin1 + self.a2 * sin2);
        let num = (num_re * num_re + num_im * num_im).sqrt();
        let den = (den_re * den_re + den_im * den_im).sqrt();
        if den <= f32::EPSILON {
            return 0.0;
        }
        num / den
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EqCurve {
    pub gains: [f32; 10],
}

impl Default for EqCurve {
    fn default() -> Self {
        Self { gains: [0.0; 10] }
    }
}

pub struct EqShared {
    curve: RwLock<EqCurve>,
    version: AtomicU64,
}

impl EqShared {
    pub fn new() -> Self {
        Self {
            curve: RwLock::new(EqCurve::default()),
            version: AtomicU64::new(0),
        }
    }

    pub fn set(&self, gains: [f32; 10]) {
        if let Ok(mut slot) = self.curve.write() {
            slot.gains = gains;
        }
        self.version.fetch_add(1, Ordering::SeqCst);
    }

    fn snapshot(&self) -> (EqCurve, u64) {
        let curve = self.curve.read().map(|value| *value).unwrap_or_default();
        (curve, self.version.load(Ordering::SeqCst))
    }
}

impl Default for EqShared {
    fn default() -> Self {
        Self::new()
    }
}

struct EqBank {
    filters: [Biquad; 10],
}

impl EqBank {
    fn build(rate: f32, gains: [f32; 10]) -> Self {
        let mut filters = [Biquad::default(); 10];
        for (index, filter) in filters.iter_mut().enumerate() {
            *filter = match index {
                0 => Biquad::shelf(rate, BANDS[0], gains[0], false),
                last if last == BANDS.len() - 1 => {
                    Biquad::shelf(rate, BANDS[last], gains[last], true)
                }
                band => Biquad::peaking(rate, BANDS[band], gains[band]),
            };
        }
        Self { filters }
    }

    fn process(&mut self, sample: f32) -> f32 {
        let mut value = sample;
        for filter in &mut self.filters {
            value = filter.process(value);
        }
        value
    }

    fn reset(&mut self) {
        for filter in &mut self.filters {
            filter.reset();
        }
    }

    #[cfg(test)]
    fn magnitude_at(&self, rate: f32, freq: f32) -> f32 {
        self.filters
            .iter()
            .map(|filter| filter.magnitude_at(rate, freq))
            .product()
    }
}

pub struct EqSource<S> {
    inner: S,
    channels: usize,
    sample_rate: u32,
    banks: Vec<EqBank>,
    shared: Arc<EqShared>,
    version: u64,
    channel: usize,
}

impl<S> EqSource<S> {
    pub fn new(inner: S, shared: Arc<EqShared>) -> Self
    where
        S: Source,
    {
        let channels = inner.channels().get() as usize;
        let sample_rate = inner.sample_rate().get();
        let (curve, version) = shared.snapshot();
        let banks = (0..channels.max(1))
            .map(|_| EqBank::build(sample_rate as f32, curve.gains))
            .collect();
        Self {
            inner,
            channels: channels.max(1),
            sample_rate,
            banks,
            shared,
            version,
            channel: 0,
        }
    }

    fn refresh(&mut self) {
        let (curve, version) = self.shared.snapshot();
        if version == self.version {
            return;
        }
        self.version = version;
        for bank in &mut self.banks {
            *bank = EqBank::build(self.sample_rate as f32, curve.gains);
        }
    }
}

impl<S> Iterator for EqSource<S>
where
    S: Source,
{
    type Item = Sample;

    fn next(&mut self) -> Option<Self::Item> {
        self.refresh();
        let sample = self.inner.next()?;
        let index = self.channel.min(self.banks.len() - 1);
        self.channel = (self.channel + 1) % self.channels;
        Some(self.banks[index].process(sample))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<S> Source for EqSource<S>
where
    S: Source,
{
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let result = self.inner.try_seek(pos);
        if result.is_ok() {
            for bank in &mut self.banks {
                bank.reset();
            }
        }
        result
    }
}

pub fn apply<S>(source: S, shared: Arc<EqShared>) -> EqSource<S>
where
    S: Source,
{
    EqSource::new(source, shared)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(rate: f32, freq: f32, count: usize) -> Vec<f32> {
        (0..count)
            .map(|index| (std::f32::consts::TAU * freq * index as f32 / rate).sin() * 0.25)
            .collect()
    }

    fn rms(samples: &[f32]) -> f32 {
        if samples.is_empty() {
            return 0.0;
        }
        (samples.iter().map(|value| value * value).sum::<f32>() / samples.len() as f32).sqrt()
    }

    fn run(gains: [f64; 10], rate: f32, samples: &[f32]) -> Vec<f32> {
        let mut bank = EqBank::build(rate, gains.map(|value| value as f32));
        samples.iter().map(|sample| bank.process(*sample)).collect()
    }

    fn db(value: f32) -> f32 {
        20.0 * value.max(1e-9).log10()
    }

    #[test]
    fn original_curve_leaves_the_signal_alone() {
        let rate = 44_100.0;
        let input = sine(rate, 440.0, 4410);
        let output = run(ORIGINAL, rate, &input);
        assert!((rms(&input) - rms(&output)).abs() < 1e-4);
    }

    #[test]
    fn bass_boost_lifts_the_low_band() {
        let rate = 44_100.0;
        let input = sine(rate, 64.0, 44_100);
        let output = run(BASS_BOOST, rate, &input);
        let lift = db(rms(&output[4410..]) / rms(&input[4410..]));
        assert!(lift > 3.0, "lift was {lift} dB");
    }

    #[test]
    fn treble_preset_lifts_highs_and_keeps_lows() {
        let rate = 44_100.0;
        let low = run(TREBLE, rate, &sine(rate, 64.0, 44_100));
        let low_input = sine(rate, 64.0, 44_100);
        let low_lift = db(rms(&low[4410..]) / rms(&low_input[4410..]));
        assert!(low_lift.abs() < 1.0, "low band changed {low_lift} dB");
        let high = sine(rate, 8000.0, 44_100);
        let high_out = run(TREBLE, rate, &high);
        let high_lift = db(rms(&high_out[4410..]) / rms(&high[4410..]));
        assert!(high_lift > 3.0, "high band lifted {high_lift} dB");
    }

    #[test]
    fn frequency_response_matches_the_requested_gain() {
        let rate = 44_100.0;
        let mut gains = [0.0f32; 10];
        gains[5] = 12.0;
        let bank = EqBank::build(rate, gains);
        let at_band = db(bank.magnitude_at(rate, 1000.0));
        let far = db(bank.magnitude_at(rate, 60.0));
        assert!((at_band - 12.0).abs() < 1.0, "at band {at_band} dB");
        assert!(far.abs() < 1.0, "far from band {far} dB");
    }

    #[test]
    fn all_bands_at_once_do_not_explode() {
        let rate = 48_000.0;
        let input = sine(rate, 1000.0, 48_000);
        let output = run(ROCK, rate, &input);
        assert!(output.iter().all(|value| value.is_finite()));
        assert!(rms(&output) < 4.0);
    }

    #[test]
    fn custom_gains_are_clamped() {
        let gains = gains_for(EffectPreset::Custom, &[40.0, -40.0]);
        assert_eq!(gains[0], 24.0);
        assert_eq!(gains[1], -24.0);
        assert_eq!(gains[2], 0.0);
    }

    #[test]
    fn presets_have_ten_bands() {
        for preset in [
            EffectPreset::Original,
            EffectPreset::BassBoost,
            EffectPreset::NextRoom,
            EffectPreset::Nightcore,
        ] {
            assert_eq!(gains_for(preset, &[]).len(), 10);
        }
    }

    struct TestSource {
        samples: std::vec::IntoIter<f32>,
    }

    impl Iterator for TestSource {
        type Item = f32;

        fn next(&mut self) -> Option<Self::Item> {
            self.samples.next()
        }
    }

    impl Source for TestSource {
        fn current_span_len(&self) -> Option<usize> {
            None
        }

        fn channels(&self) -> ChannelCount {
            ChannelCount::new(1).expect("one channel")
        }

        fn sample_rate(&self) -> SampleRate {
            SampleRate::new(44_100).expect("sample rate")
        }

        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    #[test]
    fn changing_the_curve_keeps_the_filters_running() {
        let shared = Arc::new(EqShared::new());
        let samples = sine(44_100.0, 64.0, 64);
        let mut source = EqSource::new(
            TestSource {
                samples: samples.into_iter(),
            },
            shared.clone(),
        );
        let first: Vec<f32> = (&mut source).take(32).collect();
        assert!(first.iter().any(|value| value.abs() > 0.0));
        shared.set([12.0; 10]);
        let second: Vec<f32> = (&mut source).take(32).collect();
        assert!(second.iter().any(|value| value.abs() > 0.0));
        assert!(source.next().is_none());
    }
}
