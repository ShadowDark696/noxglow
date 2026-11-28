use crate::audio::eq::{gains_from_settings, EqBank};
use crate::contract::{EffectPreset, EffectsSettings};
use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

const BLOCK: usize = 512;
const LIMIT_KNEE: f32 = 0.9;

pub const ECHO_DELAY_MS: f32 = 320.0;
pub const ECHO_FEEDBACK: f32 = 0.35;
pub const ORBIT_HZ: f32 = 0.12;
pub const ORBIT_DEPTH: f32 = 0.95;
pub const WIDE_SIDE_GAIN: f32 = 1.6;

pub fn limit(value: f32) -> f32 {
    let level = value.abs();
    if level <= LIMIT_KNEE {
        return value;
    }
    let bent = LIMIT_KNEE
        + (1.0 - LIMIT_KNEE) * (1.0 - (-(level - LIMIT_KNEE) / (1.0 - LIMIT_KNEE)).exp());
    value.signum() * bent
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    pub rate: f32,
    pub orbit: bool,
    pub wide: bool,
    pub echo: f32,
    pub reverb: f32,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            rate: 1.0,
            orbit: false,
            wide: false,
            echo: 0.0,
            reverb: 0.0,
        }
    }
}

impl Shape {
    pub fn is_flat(self) -> bool {
        self.rate == 1.0 && !self.orbit && !self.wide && self.echo == 0.0 && self.reverb == 0.0
    }
}

pub fn shape_for(preset: EffectPreset) -> Shape {
    match preset {
        EffectPreset::Nightcore => Shape {
            rate: 1.25,
            ..Shape::default()
        },
        EffectPreset::Slowed => Shape {
            rate: 0.85,
            reverb: 0.35,
            ..Shape::default()
        },
        EffectPreset::EightD => Shape {
            orbit: true,
            reverb: 0.15,
            ..Shape::default()
        },
        EffectPreset::NextRoom => Shape {
            reverb: 0.30,
            ..Shape::default()
        },
        EffectPreset::WideStereo => Shape {
            wide: true,
            ..Shape::default()
        },
        EffectPreset::Echo => Shape {
            echo: 0.35,
            ..Shape::default()
        },
        _ => Shape::default(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectsConfig {
    pub gains: [f32; 10],
    pub shape: Shape,
}

impl Default for EffectsConfig {
    fn default() -> Self {
        Self {
            gains: [0.0; 10],
            shape: Shape::default(),
        }
    }
}

pub fn config_for(settings: &EffectsSettings) -> EffectsConfig {
    EffectsConfig {
        gains: gains_from_settings(settings).map(|gain| gain as f32),
        shape: shape_for(settings.preset),
    }
}

pub struct EffectsShared {
    config: RwLock<EffectsConfig>,
    version: AtomicU64,
}

impl EffectsShared {
    pub fn new() -> Self {
        Self {
            config: RwLock::new(EffectsConfig::default()),
            version: AtomicU64::new(0),
        }
    }

    pub fn set(&self, config: EffectsConfig) {
        if let Ok(mut slot) = self.config.write() {
            *slot = config;
        }
        self.version.fetch_add(1, Ordering::SeqCst);
    }

    fn snapshot(&self) -> (EffectsConfig, u64) {
        let config = self.config.read().map(|value| *value).unwrap_or_default();
        (config, self.version.load(Ordering::SeqCst))
    }

    pub fn speed(&self) -> f32 {
        self.config
            .read()
            .map(|value| value.shape.rate)
            .unwrap_or(1.0)
    }
}

impl Default for EffectsShared {
    fn default() -> Self {
        Self::new()
    }
}

pub struct EffectsSource<S> {
    inner: S,
    shared: Arc<EffectsShared>,
    version: u64,
    config: EffectsConfig,
    source_channels: usize,
    channels: usize,
    rate: u32,
    eq: Vec<EqBank>,
    frame: Vec<f32>,
    out: Vec<f32>,
    pending: VecDeque<f32>,
    ended: bool,
}

impl<S> EffectsSource<S>
where
    S: Source,
{
    pub fn new(inner: S, shared: Arc<EffectsShared>) -> Self {
        let source_channels = (inner.channels().get() as usize).max(1);
        let channels = source_channels.max(2);
        let rate = inner.sample_rate().get();
        let (config, version) = shared.snapshot();
        let eq = (0..channels)
            .map(|_| EqBank::build(rate as f32, config.gains))
            .collect();
        Self {
            inner,
            shared,
            version,
            config,
            source_channels,
            channels,
            rate,
            eq,
            frame: vec![0.0; source_channels],
            out: vec![0.0; channels],
            pending: VecDeque::with_capacity(BLOCK * channels),
            ended: false,
        }
    }

    fn refresh(&mut self) {
        let (config, version) = self.shared.snapshot();
        if version == self.version {
            return;
        }
        self.version = version;
        self.config = config;
        for bank in &mut self.eq {
            *bank = EqBank::build(self.rate as f32, config.gains);
        }
    }

    fn read_frame(&mut self) -> bool {
        let source_channels = self.source_channels;
        for slot in 0..source_channels {
            match self.inner.next() {
                Some(value) => self.frame[slot] = value,
                None => return false,
            }
        }
        true
    }

    fn mix_frame(&mut self) {
        let source_channels = self.source_channels;
        let channels = self.channels;
        for channel in 0..channels {
            let input = self.frame[channel.min(source_channels - 1)];
            self.out[channel] = self.eq[channel].process(input);
        }
        for value in &self.out {
            self.pending.push_back(limit(*value));
        }
    }

    fn fill(&mut self) {
        self.refresh();
        for _ in 0..BLOCK {
            if !self.read_frame() {
                self.ended = true;
                break;
            }
            self.mix_frame();
        }
    }

    fn reset_state(&mut self) {
        self.pending.clear();
        for bank in &mut self.eq {
            bank.reset();
        }
    }
}

impl<S> Iterator for EffectsSource<S>
where
    S: Source,
{
    type Item = Sample;

    fn next(&mut self) -> Option<Self::Item> {
        if self.pending.is_empty() {
            if self.ended {
                return None;
            }
            self.fill();
            if self.pending.is_empty() {
                return None;
            }
        }
        self.pending.pop_front()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<S> Source for EffectsSource<S>
where
    S: Source,
{
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(self.channels as u16).unwrap_or_else(|| self.inner.channels())
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(self.rate).unwrap_or_else(|| self.inner.sample_rate())
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let result = self.inner.try_seek(pos);
        if result.is_ok() {
            self.ended = false;
            self.reset_state();
        }
        result
    }
}

pub fn apply<S>(source: S, shared: Arc<EffectsShared>) -> EffectsSource<S>
where
    S: Source,
{
    EffectsSource::new(source, shared)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestSource {
        samples: std::vec::IntoIter<f32>,
        channels: u16,
    }

    impl TestSource {
        fn stereo(samples: Vec<f32>) -> Self {
            Self {
                samples: samples.into_iter(),
                channels: 2,
            }
        }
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
            ChannelCount::new(self.channels).expect("test channels")
        }

        fn sample_rate(&self) -> SampleRate {
            SampleRate::new(44_100).expect("test sample rate")
        }

        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    fn sine_pair(rate: f32, freq: f32, frames: usize) -> Vec<f32> {
        let mut out = Vec::with_capacity(frames * 2);
        for index in 0..frames {
            let value = (std::f32::consts::TAU * freq * index as f32 / rate).sin() * 0.25;
            out.push(value);
            out.push(value);
        }
        out
    }

    fn run(config: EffectsConfig, input: &[f32]) -> Vec<f32> {
        let shared = Arc::new(EffectsShared::new());
        shared.set(config);
        let source = apply(TestSource::stereo(input.to_vec()), shared);
        source.collect()
    }

    #[test]
    fn a_flat_preset_is_bit_exact() {
        let input = sine_pair(44_100.0, 440.0, 2_000);
        let output = run(EffectsConfig::default(), &input);
        assert_eq!(input, output);
    }

    #[test]
    fn changing_the_preset_keeps_the_source_running() {
        let shared = Arc::new(EffectsShared::new());
        let input = sine_pair(44_100.0, 440.0, 128);
        let mut source = apply(TestSource::stereo(input), shared.clone());
        let first: Vec<f32> = (&mut source).take(32).collect();
        assert!(first.iter().any(|value| value.abs() > 0.0));
        shared.set(EffectsConfig {
            gains: [6.0; 10],
            ..EffectsConfig::default()
        });
        let rest: Vec<f32> = source.collect();
        assert!(rest.iter().any(|value| value.abs() > 0.0));
        assert_eq!(rest.len(), 256 - 32);
    }

    #[test]
    fn the_limiter_leaves_quiet_samples_alone() {
        for value in [-0.5, -0.1, 0.0, 0.25, 0.9] {
            assert_eq!(limit(value), value);
        }
    }

    #[test]
    fn the_limiter_never_goes_past_one() {
        for value in [1.0, 1.7, 12.0, -3.0] {
            let bent = limit(value);
            assert!(bent.abs() <= 1.0);
            assert_eq!(bent.signum(), value.signum());
        }
    }

    #[test]
    fn shapes_match_the_extension() {
        assert_eq!(shape_for(EffectPreset::Nightcore).rate, 1.25);
        assert_eq!(shape_for(EffectPreset::Slowed).rate, 0.85);
        assert!(shape_for(EffectPreset::EightD).orbit);
        assert_eq!(shape_for(EffectPreset::EightD).reverb, 0.15);
        assert_eq!(shape_for(EffectPreset::NextRoom).reverb, 0.30);
        assert!(shape_for(EffectPreset::WideStereo).wide);
        assert_eq!(shape_for(EffectPreset::Echo).echo, 0.35);
        assert!(shape_for(EffectPreset::Rock).is_flat());
    }
}
