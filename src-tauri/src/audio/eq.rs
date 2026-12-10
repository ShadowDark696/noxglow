use crate::contract::{EffectPreset, EffectsSettings};

const BANDS: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];
const Q: f32 = 1.1;
const MIN_BAND_HZ: f64 = 20.0;
const MAX_BAND_HZ: f64 = 20_000.0;

pub(crate) fn default_bands() -> [f32; 10] {
    BANDS
}

pub fn bands_for(settings: &EffectsSettings) -> [f32; 10] {
    let wanted = &settings.frequencies;
    if wanted.len() != BANDS.len() {
        return BANDS;
    }
    let mut bands = BANDS;
    for (slot, value) in bands.iter_mut().zip(wanted.iter()) {
        if !value.is_finite() || *value < MIN_BAND_HZ || *value > MAX_BAND_HZ {
            return BANDS;
        }
        *slot = *value as f32;
    }
    if bands.windows(2).any(|pair| pair[0] >= pair[1]) {
        return BANDS;
    }
    bands
}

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

pub(crate) struct EqBank {
    filters: [Biquad; 10],
}

impl EqBank {
    pub(crate) fn build(rate: f32, gains: [f32; 10], bands: [f32; 10]) -> Self {
        let mut filters = [Biquad::default(); 10];
        for (index, filter) in filters.iter_mut().enumerate() {
            *filter = match index {
                0 => Biquad::shelf(rate, bands[0], gains[0], false),
                last if last == BANDS.len() - 1 => {
                    Biquad::shelf(rate, bands[last], gains[last], true)
                }
                band => Biquad::peaking(rate, bands[band], gains[band]),
            };
        }
        Self { filters }
    }

    pub(crate) fn process(&mut self, sample: f32) -> f32 {
        let mut value = sample;
        for filter in &mut self.filters {
            value = filter.process(value);
        }
        value
    }

    pub(crate) fn reset(&mut self) {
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
        let mut bank = EqBank::build(rate, gains.map(|value| value as f32), BANDS);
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
        let bank = EqBank::build(rate, gains, BANDS);
        let at_band = db(bank.magnitude_at(rate, 1000.0));
        let far = db(bank.magnitude_at(rate, 60.0));
        assert!((at_band - 12.0).abs() < 1.0, "at band {at_band} dB");
        assert!(far.abs() < 1.0, "far from band {far} dB");
    }

    fn with_bands(frequencies: Vec<f64>) -> EffectsSettings {
        EffectsSettings {
            frequencies,
            ..EffectsSettings::default()
        }
    }

    #[test]
    fn custom_frequencies_move_the_band() {
        let rate = 44_100.0;
        let mut frequencies: Vec<f64> = BANDS.iter().map(|band| *band as f64).collect();
        frequencies[5] = 1800.0;
        let settings = with_bands(frequencies);
        let mut gains = [0.0f32; 10];
        gains[5] = 12.0;
        let bank = EqBank::build(rate, gains, bands_for(&settings));
        let at_band = db(bank.magnitude_at(rate, 1800.0));
        let near = db(bank.magnitude_at(rate, 1000.0));
        assert!((at_band - 12.0).abs() < 1.0, "at band {at_band} dB");
        assert!(near.abs() < at_band, "near band {near} dB");
    }

    #[test]
    fn bad_frequencies_fall_back_to_the_defaults() {
        assert_eq!(bands_for(&with_bands(vec![100.0; 10])), BANDS);
        assert_eq!(bands_for(&with_bands(vec![40.0; 7])), BANDS);
        assert_eq!(
            bands_for(&with_bands(
                (0..10).map(|band| 10.0 + band as f64).collect()
            )),
            BANDS
        );
        assert_eq!(
            bands_for(&with_bands(
                (0..10).map(|band| 30_000.0 + band as f64).collect()
            )),
            BANDS
        );
        assert_eq!(bands_for(&EffectsSettings::default()), BANDS);
    }

    #[test]
    fn frequencies_from_settings_keep_a_valid_ladder() {
        let ladder: [f32; 10] = [
            31.0, 63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
        ];
        let wanted = ladder.iter().map(|band| *band as f64).collect();
        assert_eq!(bands_for(&with_bands(wanted)), ladder);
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
}
