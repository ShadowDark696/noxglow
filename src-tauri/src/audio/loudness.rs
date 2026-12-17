use rusqlite::Connection;
use std::collections::VecDeque;

pub const TARGET_LUFS: f32 = -14.0;
pub const MAX_GAIN_DB: f32 = 12.0;
const ABSOLUTE_GATE: f32 = -70.0;
const RELATIVE_GATE: f32 = -10.0;

struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Biquad {
    fn new(b0: f64, b1: f64, b2: f64, a1: f64, a2: f64) -> Self {
        Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    fn shelf(rate: f64) -> Self {
        let f0 = 1_681.974_450_955_533;
        let gain = 3.999_843_853_973_347;
        let q = 0.707_175_236_955_419_6;
        let k = (std::f64::consts::PI * f0 / rate).tan();
        let vh = 10f64.powf(gain / 20.0);
        let vb = vh.powf(0.499_666_774_154_541_6);
        let a0 = 1.0 + k / q + k * k;
        Self::new(
            (vh + vb * k / q + k * k) / a0,
            2.0 * (k * k - vh) / a0,
            (vh - vb * k / q + k * k) / a0,
            2.0 * (k * k - 1.0) / a0,
            (1.0 - k / q + k * k) / a0,
        )
    }

    fn highpass(rate: f64) -> Self {
        let f0 = 38.135_470_876_024_44;
        let q = 0.500_327_037_323_877_3;
        let k = (std::f64::consts::PI * f0 / rate).tan();
        let a0 = 1.0 + k / q + k * k;
        Self::new(
            1.0,
            -2.0,
            1.0,
            2.0 * (k * k - 1.0) / a0,
            (1.0 - k / q + k * k) / a0,
        )
    }

    fn process(&mut self, value: f64) -> f64 {
        let out = self.b0 * value + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = value;
        self.y2 = self.y1;
        self.y1 = out;
        out
    }
}

struct Channel {
    shelf: Biquad,
    highpass: Biquad,
    weight: f64,
}

const SURROUND_WEIGHT: f64 = 1.41;

fn channel_weights(channels: usize) -> Vec<f64> {
    let mut weights = vec![1.0; channels.max(1)];
    if weights.len() >= 6 {
        weights[3] = 0.0;
        for weight in weights.iter_mut().skip(4) {
            *weight = SURROUND_WEIGHT;
        }
    }
    weights
}

pub struct Meter {
    channels: Vec<Channel>,
    ring: VecDeque<f64>,
    running: f64,
    block_frames: usize,
    hop_frames: usize,
    since_emit: usize,
    blocks: Vec<f64>,
}

impl Meter {
    pub fn new(rate: u32, channels: usize) -> Self {
        let rate = rate.max(1) as f64;
        let channels = channels.max(1);
        let block_frames = (rate * 0.4).round().max(1.0) as usize;
        let hop_frames = (rate * 0.1).round().max(1.0) as usize;
        Self {
            channels: channel_weights(channels)
                .into_iter()
                .map(|weight| Channel {
                    shelf: Biquad::shelf(rate),
                    highpass: Biquad::highpass(rate),
                    weight,
                })
                .collect(),
            ring: VecDeque::with_capacity(block_frames),
            running: 0.0,
            block_frames,
            hop_frames,
            since_emit: 0,
            blocks: Vec::new(),
        }
    }

    pub fn push(&mut self, frame: &[f32]) {
        let mut energy = 0.0;
        for (index, channel) in self.channels.iter_mut().enumerate() {
            if channel.weight == 0.0 {
                continue;
            }
            let value = frame.get(index).copied().unwrap_or(0.0) as f64;
            let filtered = channel.highpass.process(channel.shelf.process(value));
            energy += channel.weight * filtered * filtered;
        }
        self.running += energy;
        self.ring.push_back(energy);
        if self.ring.len() > self.block_frames {
            if let Some(dropped) = self.ring.pop_front() {
                self.running -= dropped;
            }
        }
        self.since_emit += 1;
        if self.ring.len() == self.block_frames && self.since_emit >= self.hop_frames {
            self.since_emit = 0;
            self.blocks.push(self.running / self.block_frames as f64);
        }
    }

    pub fn finish(self) -> Option<f32> {
        integrated(&self.blocks)
    }
}

fn loudness(energy: f64) -> f32 {
    (-0.691 + 10.0 * energy.max(1e-12).log10()) as f32
}

fn integrated(blocks: &[f64]) -> Option<f32> {
    let above_absolute: Vec<f64> = blocks
        .iter()
        .copied()
        .filter(|energy| loudness(*energy) > ABSOLUTE_GATE)
        .collect();
    if above_absolute.is_empty() {
        return None;
    }
    let mean = above_absolute.iter().sum::<f64>() / above_absolute.len() as f64;
    let threshold = loudness(mean) + RELATIVE_GATE;
    let gated: Vec<f64> = blocks
        .iter()
        .copied()
        .filter(|energy| {
            let level = loudness(*energy);
            level > ABSOLUTE_GATE && level > threshold
        })
        .collect();
    if gated.is_empty() {
        return None;
    }
    let mean = gated.iter().sum::<f64>() / gated.len() as f64;
    Some(loudness(mean))
}

pub fn measure(samples: &[f32], rate: u32, channels: usize) -> Option<f32> {
    let channels = channels.max(1);
    let mut meter = Meter::new(rate, channels);
    for frame in samples.chunks(channels) {
        meter.push(frame);
    }
    meter.finish()
}

pub fn gain_to(lufs: f32, target: f32) -> f32 {
    if !lufs.is_finite() {
        return 0.0;
    }
    (target - lufs).clamp(-MAX_GAIN_DB, MAX_GAIN_DB)
}

pub fn linear(gain_db: f32) -> f32 {
    10f32.powf(gain_db.clamp(-MAX_GAIN_DB, MAX_GAIN_DB) / 20.0)
}

pub fn cached_gain(connection: &Connection, track_id: &str) -> Option<f32> {
    connection
        .query_row(
            "SELECT gain_db FROM track_gain WHERE id = ?1",
            [track_id],
            |row| row.get::<_, f64>(0),
        )
        .ok()
        .map(|value| value as f32)
}

pub fn store_gain(connection: &Connection, track_id: &str, gain_db: f32) {
    let _ = connection.execute(
        "INSERT INTO track_gain (id, gain_db, measured_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET gain_db = excluded.gain_db, measured_at = excluded.measured_at",
        rusqlite::params![track_id, gain_db as f64, crate::state::now_ms()],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, channels: usize, frequency: f32, amplitude: f32, seconds: f32) -> Vec<f32> {
        let frames = (rate as f32 * seconds).round() as usize;
        let mut out = Vec::with_capacity(frames * channels);
        for index in 0..frames {
            let value =
                (std::f32::consts::TAU * frequency * index as f32 / rate as f32).sin() * amplitude;
            for _ in 0..channels {
                out.push(value);
            }
        }
        out
    }

    fn tone_on_channel(index: usize, channels: usize, amplitude: f32, seconds: f32) -> Vec<f32> {
        let rate = 48_000u32;
        let frames = (rate as f32 * seconds).round() as usize;
        let mut out = vec![0.0f32; frames * channels];
        for frame in 0..frames {
            let value =
                (std::f32::consts::TAU * 997.0 * frame as f32 / rate as f32).sin() * amplitude;
            out[frame * channels + index] = value;
        }
        out
    }

    #[test]
    fn surround_channels_weigh_more_and_the_lfe_is_ignored() {
        let front = tone_on_channel(2, 6, 0.2, 4.0);
        let surround = tone_on_channel(4, 6, 0.2, 4.0);
        let lfe = tone_on_channel(3, 6, 0.2, 4.0);
        assert_eq!(measure(&lfe, 48_000, 6), None);
        let front_lufs = measure(&front, 48_000, 6).expect("front");
        let surround_lufs = measure(&surround, 48_000, 6).expect("surround");
        let expected = 10.0 * (SURROUND_WEIGHT as f32).log10();
        assert!(
            (surround_lufs - front_lufs - expected).abs() < 0.05,
            "{front_lufs} vs {surround_lufs}"
        );
    }

    #[test]
    fn a_front_pair_in_a_surround_file_measures_like_stereo() {
        let stereo = tone(48_000, 2, 997.0, 0.2, 4.0);
        let mut surround = vec![0.0f32; stereo.len() / 2 * 6];
        for (index, frame) in stereo.as_chunks::<2>().0.iter().enumerate() {
            surround[index * 6] = frame[0];
            surround[index * 6 + 1] = frame[1];
        }
        let stereo_lufs = measure(&stereo, 48_000, 2).expect("stereo");
        let surround_lufs = measure(&surround, 48_000, 6).expect("surround");
        assert!(
            (surround_lufs - stereo_lufs).abs() < 0.02,
            "{stereo_lufs} vs {surround_lufs}"
        );
    }

    #[test]
    fn a_known_sine_lands_near_its_level() {
        let samples = tone(48_000, 2, 997.0, 0.070_794_27, 6.0);
        let lufs = measure(&samples, 48_000, 2).expect("loudness");
        assert!((lufs - -23.0).abs() < 0.2, "lufs {lufs}");
    }

    #[test]
    fn level_changes_track_the_gain() {
        let loud = measure(&tone(48_000, 2, 997.0, 0.5, 4.0), 48_000, 2).expect("loud");
        let quiet = measure(&tone(48_000, 2, 997.0, 0.25, 4.0), 48_000, 2).expect("quiet");
        assert!((loud - quiet - 6.02).abs() < 0.2, "{loud} vs {quiet}");
    }

    #[test]
    fn silence_is_not_measured() {
        let samples = vec![0.0; 48_000 * 2 * 3];
        assert_eq!(measure(&samples, 48_000, 2), None);
    }

    #[test]
    fn a_short_blip_is_too_short_to_measure() {
        let samples = tone(48_000, 2, 997.0, 0.5, 0.2);
        assert_eq!(measure(&samples, 48_000, 2), None);
    }

    #[test]
    fn gain_targets_are_clamped() {
        assert!((gain_to(-30.0, -14.0) - 12.0).abs() < 1e-6);
        assert!((gain_to(0.0, -14.0) + 12.0).abs() < 1e-6);
        assert!((gain_to(-14.0, -14.0)).abs() < 1e-6);
        assert!((gain_to(-26.0, -14.0) - 12.0).abs() < 1e-6);
    }

    #[test]
    fn linear_amplitude_matches_the_decibels() {
        assert!((linear(0.0) - 1.0).abs() < 1e-6);
        assert!((linear(-6.02) - 0.5).abs() < 0.01);
        assert!((linear(12.0) - 3.981).abs() < 0.01);
    }

    #[test]
    fn gains_survive_a_round_trip_through_the_database() {
        let connection = Connection::open_in_memory().expect("memory");
        connection
            .execute_batch("CREATE TABLE track_gain (id TEXT PRIMARY KEY, gain_db REAL NOT NULL, measured_at INTEGER NOT NULL);")
            .expect("schema");
        assert_eq!(cached_gain(&connection, "a"), None);
        store_gain(&connection, "a", -3.5);
        assert_eq!(cached_gain(&connection, "a"), Some(-3.5));
        store_gain(&connection, "a", -2.0);
        assert_eq!(cached_gain(&connection, "a"), Some(-2.0));
    }
}
