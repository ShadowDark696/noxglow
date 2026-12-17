use crate::audio::eq::{bands_for, default_bands, gains_from_settings, EqBank};
use crate::contract::{EffectPreset, EffectsSettings};
use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

const BLOCK: usize = 512;
const BUF_FRAMES: usize = BLOCK + 8;
const LIMIT_KNEE: f32 = 0.9;
const LIMIT_CEILING: f32 = 1.0;
const MIN_CEILING: f32 = 0.1;
const MIN_HEADROOM: f32 = 0.5;

const NORM_TARGET: f32 = 0.1;
const NORM_ATTACK: f32 = 0.02;
const NORM_RELEASE: f32 = 0.002;
const NORM_MAX_GAIN: f32 = 4.0;
const NORM_MIN_GAIN: f32 = 0.1;
const NORM_FALL: f32 = 0.9995;

struct Normalizer {
    gain: f32,
    envelope: f32,
}

impl Normalizer {
    fn new() -> Self {
        Self {
            gain: 1.0,
            envelope: 0.0,
        }
    }

    fn gain_for(&mut self, level: f32) -> f32 {
        if !level.is_finite() {
            return self.gain;
        }
        self.envelope = if level > self.envelope {
            level
        } else {
            self.envelope * NORM_FALL
        };
        if self.envelope > 1e-4 {
            let wanted = (NORM_TARGET / self.envelope).clamp(NORM_MIN_GAIN, NORM_MAX_GAIN);
            let step = if wanted < self.gain {
                NORM_ATTACK
            } else {
                NORM_RELEASE
            };
            self.gain += (wanted - self.gain) * step;
        }
        self.gain
    }

    fn reset(&mut self) {
        self.gain = 1.0;
        self.envelope = 0.0;
    }
}

const ECHO_DELAY_MS: f32 = 320.0;
const ECHO_FEEDBACK: f32 = 0.35;
const ORBIT_HZ: f32 = 0.12;
const ORBIT_DEPTH: f32 = 0.95;
const WIDE_SIDE_GAIN: f32 = 1.6;

fn cubic(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
    let a = -0.5 * y0 + 1.5 * y1 - 1.5 * y2 + 0.5 * y3;
    let b = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    let c = -0.5 * y0 + 0.5 * y2;
    ((a * t + b) * t + c) * t + y1
}

pub fn equal_power(progress: f32) -> (f32, f32) {
    let angle = progress.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
    (angle.cos(), angle.sin())
}

pub fn ceiling_for(ceiling: f64) -> f32 {
    if !ceiling.is_finite() {
        return LIMIT_CEILING;
    }
    (ceiling as f32).clamp(MIN_CEILING, LIMIT_CEILING)
}

fn soft_limit(value: f32, ceiling: f32) -> f32 {
    if ceiling <= 0.0 {
        return 0.0;
    }
    let knee = ceiling * LIMIT_KNEE;
    let level = value.abs();
    if level <= knee {
        return value;
    }
    let bend = ceiling - knee;
    let bent = knee + bend * (1.0 - (-(level - knee) / bend).exp());
    value.signum() * bent
}

pub fn limit_at(value: f32, ceiling: f32) -> f32 {
    soft_limit(value, ceiling.clamp(MIN_CEILING, LIMIT_CEILING))
}

pub fn limit(value: f32) -> f32 {
    limit_at(value, LIMIT_CEILING)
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
    pub frequencies: [f32; 10],
    pub normalize: bool,
    pub limiter: bool,
    pub ceiling: f32,
    pub shape: Shape,
}

impl Default for EffectsConfig {
    fn default() -> Self {
        Self {
            gains: [0.0; 10],
            frequencies: default_bands(),
            normalize: false,
            limiter: true,
            ceiling: LIMIT_CEILING,
            shape: Shape::default(),
        }
    }
}

pub fn config_for(settings: &EffectsSettings) -> EffectsConfig {
    EffectsConfig {
        gains: gains_from_settings(settings).map(|gain| gain as f32),
        frequencies: bands_for(settings),
        normalize: settings.normalize,
        limiter: settings.limiter.enabled,
        ceiling: ceiling_for(settings.limiter.ceiling),
        shape: shape_for(settings.preset),
    }
}

pub struct EffectsShared {
    config: RwLock<EffectsConfig>,
    version: AtomicU64,
    headroom: AtomicU32,
}

impl EffectsShared {
    pub fn new() -> Self {
        Self {
            config: RwLock::new(EffectsConfig::default()),
            version: AtomicU64::new(0),
            headroom: AtomicU32::new(1.0f32.to_bits()),
        }
    }

    pub fn set(&self, config: EffectsConfig) {
        if let Ok(mut slot) = self.config.write() {
            *slot = config;
        }
        self.version.fetch_add(1, Ordering::SeqCst);
    }

    pub fn set_headroom(&self, headroom: f32) {
        let value = if headroom.is_finite() {
            headroom.clamp(MIN_HEADROOM, 1.0)
        } else {
            1.0
        };
        self.headroom.store(value.to_bits(), Ordering::Relaxed);
    }

    pub fn headroom(&self) -> f32 {
        f32::from_bits(self.headroom.load(Ordering::Relaxed)).clamp(MIN_HEADROOM, 1.0)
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

pub fn scaled_duration_ms(duration_ms: u64, rate: f32) -> u64 {
    if !rate.is_finite() || rate <= 0.0 || rate == 1.0 {
        return duration_ms;
    }
    (duration_ms as f64 / rate as f64).round() as u64
}

const COMB_TUNING: [usize; 4] = [1116, 1188, 1277, 1356];
const ALLPASS_TUNING: [usize; 2] = [556, 441];
const STEREO_SPREAD: usize = 23;
const ROOM: f32 = 0.84;
const DAMP: f32 = 0.2;
const REVERB_SCALE: f32 = 0.25;

struct DelayLine {
    buffer: Vec<f32>,
    index: usize,
}

impl DelayLine {
    fn new(len: usize) -> Self {
        Self {
            buffer: vec![0.0; len.max(1)],
            index: 0,
        }
    }

    fn peek(&self) -> f32 {
        self.buffer[self.index]
    }

    fn write(&mut self, value: f32) {
        self.buffer[self.index] = value;
        self.index += 1;
        if self.index == self.buffer.len() {
            self.index = 0;
        }
    }

    fn clear(&mut self) {
        self.buffer.fill(0.0);
        self.index = 0;
    }
}

struct Echo {
    left: DelayLine,
    right: DelayLine,
}

impl Echo {
    fn new(rate: u32) -> Self {
        let len = ((ECHO_DELAY_MS / 1000.0) * rate as f32).round() as usize;
        Self {
            left: DelayLine::new(len),
            right: DelayLine::new(len),
        }
    }

    fn process(&mut self, left: f32, right: f32) -> (f32, f32) {
        let out_left = self.left.peek();
        let out_right = self.right.peek();
        self.left.write(left + out_left * ECHO_FEEDBACK);
        self.right.write(right + out_right * ECHO_FEEDBACK);
        (out_left, out_right)
    }

    fn clear(&mut self) {
        self.left.clear();
        self.right.clear();
    }
}

struct Comb {
    line: DelayLine,
    store: f32,
}

impl Comb {
    fn new(len: usize) -> Self {
        Self {
            line: DelayLine::new(len),
            store: 0.0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let out = self.line.peek();
        self.store = out * (1.0 - DAMP) + self.store * DAMP;
        self.line.write(input + self.store * ROOM);
        out
    }

    fn clear(&mut self) {
        self.line.clear();
        self.store = 0.0;
    }
}

struct AllPass {
    line: DelayLine,
}

impl AllPass {
    fn new(len: usize) -> Self {
        Self {
            line: DelayLine::new(len),
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let buffered = self.line.peek();
        self.line.write(input + buffered * 0.5);
        buffered - input
    }

    fn clear(&mut self) {
        self.line.clear();
    }
}

struct ReverbChannel {
    combs: Vec<Comb>,
    allpasses: Vec<AllPass>,
}

impl ReverbChannel {
    fn new(rate: u32, spread: usize) -> Self {
        let scale = rate as f32 / 44_100.0;
        let combs = COMB_TUNING
            .iter()
            .map(|tuning| Comb::new(((tuning + spread) as f32 * scale).round() as usize))
            .collect();
        let allpasses = ALLPASS_TUNING
            .iter()
            .map(|tuning| AllPass::new(((tuning + spread) as f32 * scale).round() as usize))
            .collect();
        Self { combs, allpasses }
    }

    fn process(&mut self, input: f32) -> f32 {
        let mut value = 0.0;
        for comb in &mut self.combs {
            value += comb.process(input);
        }
        for allpass in &mut self.allpasses {
            value = allpass.process(value);
        }
        value
    }

    fn clear(&mut self) {
        for comb in &mut self.combs {
            comb.clear();
        }
        for allpass in &mut self.allpasses {
            allpass.clear();
        }
    }
}

struct Reverb {
    left: ReverbChannel,
    right: ReverbChannel,
}

impl Reverb {
    fn new(rate: u32) -> Self {
        Self {
            left: ReverbChannel::new(rate, 0),
            right: ReverbChannel::new(rate, STEREO_SPREAD),
        }
    }

    fn process(&mut self, left: f32, right: f32) -> (f32, f32) {
        (
            self.left.process(left) * REVERB_SCALE,
            self.right.process(right) * REVERB_SCALE,
        )
    }

    fn clear(&mut self) {
        self.left.clear();
        self.right.clear();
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
    buf: Vec<f32>,
    frames: usize,
    index: usize,
    phase: f64,
    orbit: f64,
    prev: Vec<f32>,
    exhausted: bool,
    ended: bool,
    echo: Option<Echo>,
    reverb: Option<Reverb>,
    normalizer: Normalizer,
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
            .map(|_| EqBank::build(rate as f32, config.gains, config.frequencies))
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
            buf: Vec::with_capacity(BUF_FRAMES * source_channels),
            frames: 0,
            index: 0,
            phase: 0.0,
            orbit: 0.0,
            prev: vec![0.0; source_channels],
            exhausted: false,
            ended: false,
            echo: (channels == 2).then(|| Echo::new(rate)),
            reverb: (channels == 2).then(|| Reverb::new(rate)),
            normalizer: Normalizer::new(),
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
            *bank = EqBank::build(self.rate as f32, config.gains, config.frequencies);
        }
        if !config.normalize {
            self.normalizer.reset();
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

    fn ensure(&mut self, need: usize) -> bool {
        if self.index + need <= self.frames {
            return true;
        }
        let source_channels = self.source_channels;
        if self.index > 0 {
            let keep = self.frames - self.index;
            self.buf.copy_within(
                self.index * source_channels..self.frames * source_channels,
                0,
            );
            self.buf.truncate(keep * source_channels);
            self.frames = keep;
            self.index = 0;
        }
        while self.frames < BUF_FRAMES && !self.exhausted {
            if !self.read_frame() {
                self.exhausted = true;
                break;
            }
            self.buf.extend_from_slice(&self.frame);
            self.frames += 1;
        }
        self.index + need <= self.frames
    }

    fn advance(&mut self) {
        let source_channels = self.source_channels;
        if self.index < self.frames {
            let start = self.index * source_channels;
            self.prev
                .copy_from_slice(&self.buf[start..start + source_channels]);
        }
        self.index += 1;
    }

    fn frame_sample(&self, index: usize, channel: usize) -> f32 {
        let source_channels = self.source_channels;
        let slot = index
            .min(self.frames.saturating_sub(1))
            .saturating_mul(source_channels);
        self.buf[slot + channel]
    }

    fn next_frame(&mut self) -> bool {
        let rate = self.config.shape.rate as f64;
        if !self.ensure(if rate == 1.0 { 1 } else { 3 }) {
            if self.index >= self.frames {
                return false;
            }
            let source_channels = self.source_channels;
            let start = self.index * source_channels;
            self.frame
                .copy_from_slice(&self.buf[start..start + source_channels]);
            self.advance();
            return true;
        }
        let source_channels = self.source_channels;
        if rate == 1.0 {
            let start = self.index * source_channels;
            self.frame
                .copy_from_slice(&self.buf[start..start + source_channels]);
            self.advance();
            return true;
        }
        let position = self.phase as f32;
        let base = self.index.saturating_sub(1);
        for channel in 0..source_channels {
            let y0 = if self.index == 0 {
                self.prev[channel]
            } else {
                self.frame_sample(base, channel)
            };
            let y1 = self.frame_sample(self.index, channel);
            let y2 = self.frame_sample(self.index + 1, channel);
            let y3 = self.frame_sample(self.index + 2, channel);
            self.frame[channel] = cubic(y0, y1, y2, y3, position);
        }
        self.phase += rate;
        while self.phase >= 1.0 {
            self.phase -= 1.0;
            self.advance();
        }
        true
    }

    fn pan_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        if !self.config.shape.orbit {
            return (left, right);
        }
        let pan = (ORBIT_DEPTH * self.orbit.sin() as f32).clamp(-1.0, 1.0);
        self.orbit += std::f64::consts::TAU * ORBIT_HZ as f64 / self.rate as f64;
        if self.orbit >= std::f64::consts::TAU {
            self.orbit -= std::f64::consts::TAU;
        }
        if pan <= 0.0 {
            let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_2;
            (left + right * angle.cos(), right * angle.sin())
        } else {
            let angle = pan * std::f32::consts::FRAC_PI_2;
            (left * angle.sin(), right + left * angle.cos())
        }
    }

    fn widen_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        if !self.config.shape.wide {
            return (left, right);
        }
        let mid = (left + right) * 0.5;
        let side = (left - right) * 0.5 * WIDE_SIDE_GAIN;
        (mid + side, mid - side)
    }

    fn mix_frame(&mut self) {
        let source_channels = self.source_channels;
        let channels = self.channels;
        for channel in 0..channels {
            let input = self.frame[channel.min(source_channels - 1)];
            self.out[channel] = self.eq[channel].process(input);
        }
        if self.config.normalize {
            let level = self
                .out
                .iter()
                .fold(0.0f32, |peak, value| peak.max(value.abs()));
            let gain = self.normalizer.gain_for(level);
            for value in &mut self.out {
                *value *= gain;
            }
        }
        if channels == 2 {
            let (left, right) = self.pan_frame(self.out[0], self.out[1]);
            let (dry_left, dry_right) = self.widen_frame(left, right);
            let (echo_left, echo_right) = match self.echo.as_mut() {
                Some(echo) => echo.process(left, right),
                None => (0.0, 0.0),
            };
            let (reverb_left, reverb_right) = match self.reverb.as_mut() {
                Some(reverb) => reverb.process(left, right),
                None => (0.0, 0.0),
            };
            let gain = self.config.shape;
            self.out[0] = dry_left + echo_left * gain.echo + reverb_left * gain.reverb;
            self.out[1] = dry_right + echo_right * gain.echo + reverb_right * gain.reverb;
        }
        let ceiling =
            self.config.ceiling.clamp(MIN_CEILING, LIMIT_CEILING) * self.shared.headroom();
        let limiter = self.config.limiter;
        for value in &self.out {
            self.pending.push_back(if limiter {
                soft_limit(*value, ceiling)
            } else {
                *value
            });
        }
    }

    fn fill(&mut self) {
        self.refresh();
        for _ in 0..BLOCK {
            if !self.next_frame() {
                self.ended = true;
                break;
            }
            self.mix_frame();
        }
    }

    fn reset_state(&mut self) {
        self.pending.clear();
        self.buf.clear();
        self.frames = 0;
        self.index = 0;
        self.phase = 0.0;
        self.orbit = 0.0;
        self.exhausted = false;
        self.prev.fill(0.0);
        for bank in &mut self.eq {
            bank.reset();
        }
        self.normalizer.reset();
        if let Some(echo) = self.echo.as_mut() {
            echo.clear();
        }
        if let Some(reverb) = self.reverb.as_mut() {
            reverb.clear();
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
        let rate = self.config.shape.rate as f64;
        self.inner.total_duration().map(|total| {
            if rate > 0.0 && rate != 1.0 {
                total.div_f64(rate)
            } else {
                total
            }
        })
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        let rate = self.config.shape.rate as f64;
        let source_pos = if rate > 0.0 && rate != 1.0 {
            pos.mul_f64(rate)
        } else {
            pos
        };
        let result = self.inner.try_seek(source_pos);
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
        total: Option<Duration>,
        seeked: Arc<std::sync::Mutex<Option<Duration>>>,
    }

    impl TestSource {
        fn stereo(samples: Vec<f32>) -> Self {
            Self {
                samples: samples.into_iter(),
                channels: 2,
                total: None,
                seeked: Arc::new(std::sync::Mutex::new(None)),
            }
        }

        fn mono(samples: Vec<f32>) -> Self {
            Self {
                channels: 1,
                ..Self::stereo(samples)
            }
        }

        fn with_total(samples: Vec<f32>, total: Duration) -> Self {
            Self {
                total: Some(total),
                ..Self::stereo(samples)
            }
        }

        fn logging_seeks(samples: Vec<f32>) -> (Self, Arc<std::sync::Mutex<Option<Duration>>>) {
            let seeked = Arc::new(std::sync::Mutex::new(None));
            (
                Self {
                    seeked: seeked.clone(),
                    ..Self::stereo(samples)
                },
                seeked,
            )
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
            self.total
        }

        fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
            if let Ok(mut slot) = self.seeked.lock() {
                *slot = Some(pos);
            }
            Ok(())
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
    fn the_crossfade_curve_keeps_power_steady() {
        assert_eq!(equal_power(0.0), (1.0, 0.0));
        let (end_out, end_in) = equal_power(1.0);
        assert!(end_out.abs() < 1e-6);
        assert!((end_in - 1.0).abs() < 1e-6);
        for step in 0..=100 {
            let (out, into) = equal_power(step as f32 / 100.0);
            let power = out * out + into * into;
            assert!((power - 1.0).abs() < 1e-4, "power {power}");
        }
    }

    #[test]
    fn the_limiter_leaves_quiet_samples_alone() {
        for value in [-0.5, -0.1, 0.0, 0.25, 0.9] {
            assert_eq!(limit(value), value);
        }
    }

    #[test]
    fn headroom_stays_in_a_safe_range() {
        let shared = EffectsShared::new();
        assert_eq!(shared.headroom(), 1.0);
        shared.set_headroom(0.75);
        assert!((shared.headroom() - 0.75).abs() < 1e-6);
        shared.set_headroom(f32::NAN);
        assert_eq!(shared.headroom(), 1.0);
        shared.set_headroom(0.1);
        assert_eq!(shared.headroom(), MIN_HEADROOM);
        shared.set_headroom(2.0);
        assert_eq!(shared.headroom(), 1.0);
    }

    #[test]
    fn the_crossfade_headroom_lowers_the_limiter_ceiling_for_both_decks() {
        let boosted: Vec<f32> = sine_pair(44_100.0, 440.0, 4_000)
            .iter()
            .map(|sample| sample * 8.0)
            .collect();
        let shared = Arc::new(EffectsShared::new());
        shared.set(EffectsConfig::default());
        let full: Vec<f32> = apply(TestSource::stereo(boosted.clone()), shared.clone()).collect();
        let peak_full = full
            .iter()
            .fold(0.0f32, |peak, value| peak.max(value.abs()));
        assert!(peak_full <= LIMIT_CEILING + 1e-5, "peak {peak_full}");
        assert!(peak_full > 0.95, "peak {peak_full}");
        let headroom = 0.5f32.sqrt();
        shared.set_headroom(headroom);
        let split: Vec<f32> = apply(TestSource::stereo(boosted), shared.clone()).collect();
        let peak_split = split
            .iter()
            .fold(0.0f32, |peak, value| peak.max(value.abs()));
        assert!(peak_split <= headroom + 1e-5, "peak {peak_split}");
        assert!(peak_split > headroom * 0.9, "peak {peak_split}");
    }

    #[test]
    fn the_limiter_never_goes_past_one() {
        for value in [1.0, 1.7, 12.0, -3.0] {
            let bent = limit(value);
            assert!(bent.abs() <= 1.0);
            assert_eq!(bent.signum(), value.signum());
        }
    }

    fn peak(samples: &[f32]) -> f32 {
        samples
            .iter()
            .fold(0.0f32, |top, value| top.max(value.abs()))
    }

    fn scaled(samples: &[f32], factor: f32) -> Vec<f32> {
        samples.iter().map(|value| value * factor).collect()
    }

    fn normalized_run(input: &[f32]) -> Vec<f32> {
        let config = EffectsConfig {
            normalize: true,
            ..EffectsConfig::default()
        };
        let output = run(config, input);
        assert!(output.iter().all(|value| value.is_finite()));
        output
    }

    #[test]
    fn normalization_lifts_a_quiet_signal() {
        let input = scaled(&sine_pair(44_100.0, 440.0, 88_200), 0.2);
        let output = normalized_run(&input);
        let tail = peak(&output[output.len() / 2..]);
        assert!((tail - NORM_TARGET).abs() < 0.02, "peak {tail}");
    }

    #[test]
    fn normalization_pulls_a_loud_signal_down() {
        let input = scaled(&sine_pair(44_100.0, 440.0, 88_200), 3.2);
        let output = normalized_run(&input);
        let tail = peak(&output[output.len() / 2..]);
        assert!((tail - NORM_TARGET).abs() < 0.02, "peak {tail}");
    }

    #[test]
    fn normalization_leaves_a_signal_at_the_target_alone() {
        let input = scaled(&sine_pair(44_100.0, 440.0, 44_100), 0.4);
        let output = normalized_run(&input);
        let tail = peak(&output[output.len() / 2..]);
        assert!((tail - NORM_TARGET).abs() < 0.02, "peak {tail}");
    }

    #[test]
    fn silence_does_not_drive_the_normalizer() {
        let input = vec![0.0; 4_410];
        let output = normalized_run(&input);
        assert!(output.iter().all(|value| *value == 0.0));
    }

    #[test]
    fn the_limiter_ceiling_moves_with_the_setting() {
        for value in [1.5, 4.0, -2.0] {
            let bent = limit_at(value, 0.5);
            assert!(bent.abs() <= 0.5);
            assert_eq!(bent.signum(), value.signum());
        }
        assert_eq!(limit_at(0.4, 0.5), 0.4);
        assert_eq!(ceiling_for(4.0), LIMIT_CEILING);
        assert_eq!(ceiling_for(0.0), MIN_CEILING);
        assert_eq!(ceiling_for(f64::NAN), LIMIT_CEILING);
    }

    #[test]
    fn the_chain_caps_at_the_chosen_ceiling() {
        let input = scaled(&sine_pair(44_100.0, 440.0, 44_100), 3.6);
        let config = EffectsConfig {
            gains: [12.0; 10],
            ceiling: 0.5,
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        assert!(output.iter().all(|value| value.abs() <= 0.5));
    }

    #[test]
    fn the_chain_passes_over_one_when_the_limiter_is_off() {
        let input = scaled(&sine_pair(44_100.0, 440.0, 4_410), 3.6);
        let config = EffectsConfig {
            gains: [12.0; 10],
            limiter: false,
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        assert!(output.iter().any(|value| value.abs() > 1.0));
    }

    #[test]
    fn the_settings_default_keeps_the_limiter_on() {
        let config = config_for(&EffectsSettings::default());
        assert!(config.limiter);
        assert_eq!(config.ceiling, LIMIT_CEILING);
        let off = EffectsSettings {
            limiter: crate::contract::LimiterSettings {
                enabled: false,
                ceiling: 4.0,
            },
            ..EffectsSettings::default()
        };
        let config = config_for(&off);
        assert!(!config.limiter);
        assert_eq!(config.ceiling, LIMIT_CEILING);
    }

    #[test]
    fn a_boosted_chain_stays_inside_the_limiter() {
        let input = scaled(&sine_pair(44_100.0, 440.0, 44_100), 3.6);
        let config = EffectsConfig {
            gains: [12.0; 10],
            normalize: true,
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        assert!(output.iter().all(|value| value.is_finite()));
        assert!(output.iter().all(|value| value.abs() <= 1.0));
    }

    #[test]
    fn moving_the_bands_lifts_a_second_frequency() {
        let mut frequencies = default_bands();
        frequencies[5] = 2_000.0;
        let mut gains = [0.0f32; 10];
        gains[5] = 12.0;
        let config = EffectsConfig {
            gains,
            frequencies,
            ..EffectsConfig::default()
        };
        let moved = run(config, &sine_pair(44_100.0, 2_000.0, 44_100));
        let untouched = run(config, &sine_pair(44_100.0, 8_000.0, 44_100));
        let moved_rms = rms_between(&moved, 2, 0, 22_050, 44_100);
        let untouched_rms = rms_between(&untouched, 2, 0, 22_050, 44_100);
        assert!(
            moved_rms > untouched_rms * 2.0,
            "{moved_rms} vs {untouched_rms}"
        );
    }

    #[test]
    #[ignore = "benchmark, run with --ignored --nocapture"]
    fn eq_chain_block_cost() {
        use std::time::Instant;

        let rate = 44_100.0f32;
        let frames = 44_100 * 60;
        let input = sine_pair(rate, 440.0, frames);
        let rock = crate::audio::eq::gains_for(EffectPreset::Rock, &[]).map(|gain| gain as f32);
        let cases = [
            ("flat", EffectsConfig::default()),
            (
                "ten bands",
                EffectsConfig {
                    gains: rock,
                    ..EffectsConfig::default()
                },
            ),
            (
                "ten bands and normalize",
                EffectsConfig {
                    gains: rock,
                    normalize: true,
                    ..EffectsConfig::default()
                },
            ),
        ];
        let blocks = frames / BLOCK;
        for (name, config) in cases {
            let started = Instant::now();
            let output = run(config, &input);
            let elapsed = started.elapsed().as_secs_f64();
            assert!(output.iter().all(|value| value.is_finite()));
            println!(
                "{name}: {blocks} blocks of {BLOCK} frames in {elapsed:.3} s, {:.1} us per block, {:.2} percent of one core",
                elapsed * 1e6 / blocks as f64,
                elapsed / 60.0 * 100.0
            );
        }
    }

    fn zero_crossings(samples: &[f32], channels: usize) -> usize {
        let mut count = 0;
        let mut previous = 0.0;
        for frame in samples.chunks(channels) {
            let value = frame[0];
            if previous <= 0.0 && value > 0.0 {
                count += 1;
            }
            previous = value;
        }
        count
    }

    #[test]
    fn nightcore_runs_faster_and_higher() {
        let rate = 44_100.0;
        let frames = 22_050;
        let input = sine_pair(rate, 440.0, frames);
        let config = EffectsConfig {
            shape: shape_for(EffectPreset::Nightcore),
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        let out_frames = output.len() / 2;
        let expected = frames as f64 / 1.25;
        assert!(
            (out_frames as f64 - expected).abs() < 4.0,
            "frames {out_frames}"
        );
        let seconds = out_frames as f64 / rate as f64;
        let frequency = zero_crossings(&output, 2) as f64 / seconds;
        assert!((frequency - 550.0).abs() < 10.0, "frequency {frequency}");
    }

    #[test]
    fn slowed_runs_slower_and_lower() {
        let rate = 44_100.0;
        let frames = 22_050;
        let input = sine_pair(rate, 1000.0, frames);
        let config = EffectsConfig {
            shape: shape_for(EffectPreset::Slowed),
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        let out_frames = output.len() / 2;
        assert!(out_frames > frames);
        let seconds = out_frames as f64 / rate as f64;
        let frequency = zero_crossings(&output, 2) as f64 / seconds;
        assert!((frequency - 850.0).abs() < 15.0, "frequency {frequency}");
    }

    #[test]
    fn the_bar_shows_the_sped_up_duration() {
        let shared = Arc::new(EffectsShared::new());
        shared.set(EffectsConfig {
            shape: shape_for(EffectPreset::Nightcore),
            ..EffectsConfig::default()
        });
        let source = apply(
            TestSource::with_total(sine_pair(44_100.0, 440.0, 100), Duration::from_secs(180)),
            shared,
        );
        assert_eq!(source.total_duration(), Some(Duration::from_secs(144)));
    }

    #[test]
    fn seek_is_translated_to_the_source_timeline() {
        let shared = Arc::new(EffectsShared::new());
        shared.set(EffectsConfig {
            shape: shape_for(EffectPreset::Slowed),
            ..EffectsConfig::default()
        });
        let (inner, seeked) = TestSource::logging_seeks(sine_pair(44_100.0, 440.0, 100));
        let mut source = apply(inner, shared);
        source.try_seek(Duration::from_secs(60)).expect("seek");
        let requested = seeked
            .lock()
            .expect("seek log")
            .expect("a seek should reach the decoder");
        let drift = requested.as_millis() as i64 - 51_000;
        assert!(drift.abs() < 2, "asked for {requested:?}");
    }

    #[test]
    fn scaled_durations_round_to_the_bar() {
        assert_eq!(scaled_duration_ms(180_000, 1.25), 144_000);
        assert_eq!(scaled_duration_ms(180_000, 1.0), 180_000);
        assert_eq!(scaled_duration_ms(180_000, 0.0), 180_000);
        assert_eq!(scaled_duration_ms(180_000, 0.85), 211_765);
    }

    fn rms_between(
        samples: &[f32],
        channels: usize,
        channel: usize,
        from: usize,
        to: usize,
    ) -> f32 {
        let mut sum = 0.0;
        let mut count = 0;
        for (index, frame) in samples.chunks(channels).enumerate() {
            if index >= from && index < to {
                sum += frame[channel] * frame[channel];
                count += 1;
            }
        }
        if count == 0 {
            return 0.0;
        }
        (sum / count as f32).sqrt()
    }

    #[test]
    fn eight_d_swings_between_the_two_sides() {
        let rate = 44_100.0;
        let frames = 370_000;
        let input = sine_pair(rate, 440.0, frames);
        let config = EffectsConfig {
            shape: shape_for(EffectPreset::EightD),
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        let early_right = rms_between(&output, 2, 1, 22_050, 154_350);
        let early_left = rms_between(&output, 2, 0, 22_050, 154_350);
        assert!(
            early_right > early_left * 1.05,
            "{early_left} vs {early_right}"
        );
        let late_left = rms_between(&output, 2, 0, 207_000, 339_000);
        let late_right = rms_between(&output, 2, 1, 207_000, 339_000);
        assert!(late_left > late_right * 1.05, "{late_left} vs {late_right}");
    }

    #[test]
    fn mono_is_duplicated_before_the_orbit() {
        let input: Vec<f32> = (0..4_410)
            .map(|index| (std::f32::consts::TAU * 440.0 * index as f32 / 44_100.0).sin() * 0.25)
            .collect();
        let shared = Arc::new(EffectsShared::new());
        shared.set(EffectsConfig {
            shape: shape_for(EffectPreset::EightD),
            ..EffectsConfig::default()
        });
        let mut source = apply(TestSource::mono(input), shared);
        assert_eq!(source.channels().get(), 2);
        let output: Vec<f32> = (&mut source).take(64).collect();
        assert!(output.iter().any(|value| *value != 0.0));
        assert!(output.chunks(2).any(|frame| frame[0] != frame[1]));
    }

    fn correlation(samples: &[f32]) -> f32 {
        let mut sum_lr = 0.0;
        let mut sum_ll = 0.0;
        let mut sum_rr = 0.0;
        for frame in samples.chunks(2) {
            sum_lr += frame[0] * frame[1];
            sum_ll += frame[0] * frame[0];
            sum_rr += frame[1] * frame[1];
        }
        if sum_ll <= 0.0 || sum_rr <= 0.0 {
            return 1.0;
        }
        sum_lr / (sum_ll.sqrt() * sum_rr.sqrt())
    }

    fn skewed_pair(rate: f32, frames: usize) -> Vec<f32> {
        let mut out = Vec::with_capacity(frames * 2);
        for index in 0..frames {
            let time = index as f32 / rate;
            let left = (std::f32::consts::TAU * 440.0 * time).sin() * 0.2;
            let right = left + (std::f32::consts::TAU * 660.0 * time).sin() * 0.06;
            out.push(left);
            out.push(right);
        }
        out
    }

    #[test]
    fn wide_stereo_lowers_the_correlation() {
        let input = skewed_pair(44_100.0, 4_410);
        let config = EffectsConfig {
            shape: shape_for(EffectPreset::WideStereo),
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        let before = correlation(&input);
        let after = correlation(&output);
        assert!(before > 0.95, "input correlation {before}");
        assert!(after < before - 0.05, "{before} -> {after}");
        assert!(output.iter().all(|value| value.is_finite()));
        assert!(output.iter().all(|value| value.abs() <= 1.0));
    }

    #[test]
    fn wide_stereo_leaves_a_mono_signal_alone() {
        let input = sine_pair(44_100.0, 440.0, 1_000);
        let config = EffectsConfig {
            shape: shape_for(EffectPreset::WideStereo),
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        assert_eq!(output, input);
    }

    fn impulse(frames: usize, level: f32) -> Vec<f32> {
        let mut out = vec![0.0; frames * 2];
        out[0] = level;
        out[1] = level;
        out
    }

    fn energy_between(samples: &[f32], from: usize, to: usize) -> f32 {
        samples
            .chunks(2)
            .enumerate()
            .filter(|(index, _)| *index >= from && *index < to)
            .map(|(_, frame)| frame[0] * frame[0] + frame[1] * frame[1])
            .sum()
    }

    #[test]
    fn echo_comes_back_after_the_extension_delay() {
        let input = impulse(16_000, 0.5);
        let config = EffectsConfig {
            shape: shape_for(EffectPreset::Echo),
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        let delay = (ECHO_DELAY_MS / 1000.0 * 44_100.0).round() as usize;
        assert!((output[0] - 0.5).abs() < 1e-6);
        let echo = output[delay * 2];
        assert!((echo - 0.175).abs() < 0.01, "echo {echo}");
        assert!(energy_between(&output, 1, delay - 1) < 1e-12);
    }

    #[test]
    fn reverb_leaves_a_tail_that_fades() {
        let input = impulse(88_200, 0.5);
        let config = EffectsConfig {
            shape: shape_for(EffectPreset::NextRoom),
            ..EffectsConfig::default()
        };
        let output = run(config, &input);
        let early = energy_between(&output, 2_205, 4_410);
        let later = energy_between(&output, 44_100, 66_150);
        assert!(early > 0.0, "the reverb should ring");
        assert!(later < early, "the tail has to fade");
        assert!(output.iter().all(|value| value.is_finite()));
        assert!(output.iter().all(|value| value.abs() <= 1.0));
    }

    #[test]
    fn switching_presets_midway_does_not_click() {
        let rate = 44_100.0;
        let shared = Arc::new(EffectsShared::new());
        let input = sine_pair(rate, 440.0, 44_100);
        let mut source = apply(TestSource::stereo(input), shared.clone());
        let mut output: Vec<f32> = (&mut source).take(20_000).collect();
        shared.set(EffectsConfig {
            shape: shape_for(EffectPreset::Nightcore),
            ..EffectsConfig::default()
        });
        output.extend((&mut source).take(20_000));
        shared.set(EffectsConfig {
            shape: shape_for(EffectPreset::EightD),
            ..EffectsConfig::default()
        });
        output.extend(source);
        assert!(output.iter().all(|value| value.is_finite()));
        let biggest = output
            .chunks(2)
            .zip(output.chunks(2).skip(1))
            .map(|(frame, next)| (frame[0] - next[0]).abs().max((frame[1] - next[1]).abs()))
            .fold(0.0f32, f32::max);
        assert!(biggest < 0.5, "jump of {biggest}");
    }

    #[test]
    #[ignore]
    fn full_chain_cpu_cost() {
        let rate = 44_100.0f32;
        let seconds = 60.0f64;
        let frames = (rate as f64 * seconds) as usize;
        let input = sine_pair(rate, 440.0, frames);
        let presets = [
            EffectPreset::Nightcore,
            EffectPreset::Echo,
            EffectPreset::EightD,
            EffectPreset::WideStereo,
        ];
        for preset in presets {
            let config = EffectsConfig {
                shape: shape_for(preset),
                ..EffectsConfig::default()
            };
            let started = std::time::Instant::now();
            let output = run(config, &input);
            let elapsed = started.elapsed().as_secs_f64();
            let expected = (frames as f64 / config.shape.rate as f64).round() as usize;
            let drift = (output.len() / 2) as i64 - expected as i64;
            assert!(drift.abs() <= 4, "{preset:?} drifted {drift} frames");
            println!(
                "{preset:?}: {seconds} s de audio en {elapsed:.2} s, {:.2}x tiempo real",
                seconds / elapsed.max(f64::EPSILON)
            );
            assert!(elapsed < seconds * 20.0, "{preset:?} took {elapsed:.2} s");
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
        assert_eq!(shape_for(EffectPreset::Rock), Shape::default());
        assert_eq!(shape_for(EffectPreset::Custom), Shape::default());
    }
}
