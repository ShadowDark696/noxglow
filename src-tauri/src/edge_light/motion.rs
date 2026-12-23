use super::colors::{oklab_from, rgb_from, rgb_from_oklab, Hsb, Rgb};
use crate::contract::{BeatFrame, EdgeMotion};
use std::f64::consts::TAU;

const FLOW_LAP: f64 = 20.0;
const MUSIC_LAP: f64 = 15.0;
const HUSHED: f64 = 0.25;
const STILL_REACH: f64 = 1.28;
const NEW_SONG_BLEND: f64 = 0.6;
const STEP_BLEND: f64 = 0.08;
const FLOW_RIPPLE_EVERY: f64 = 1.8;
const RIPPLE_LIFE: f64 = 3.0;
const RIPPLE_SLOTS: usize = 4;
const FADE_IN: f64 = 0.9;
const FADE_OUT: f64 = 0.7;
const TEMPO_WINDOW: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub is_twin: bool,
    pub speed: f64,
    pub reach: f64,
    pub drops: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub motion: EdgeMotion,
    pub sensitivity: f64,
    pub reaction: f64,
    pub smoothness: f64,
    pub tail_length: f64,
    pub particles: f64,
    pub thickness: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub presence: f64,
    pub pulse: f64,
    pub swell: f64,
    pub wiggle: f64,
    pub head_a: f64,
    pub head_b: f64,
    pub span: f64,
    pub taper: f64,
    pub drift: f64,
    pub beat: f64,
    pub sparkle: f64,
    pub band: f64,
    pub is_still: bool,
    pub drops: [f64; RIPPLE_SLOTS],
    pub drop_at: [f64; RIPPLE_SLOTS],
    pub color_a: Rgb,
    pub color_b: Rgb,
}

#[derive(Clone, Copy)]
struct Ramp {
    from: f64,
    to: f64,
    since: f64,
    length: f64,
}

#[derive(Clone, Copy)]
struct Ripple {
    born: f64,
    at: f64,
}

fn approach(seconds: f64, lag: f64) -> f64 {
    1.0 - (-seconds / lag).exp()
}

fn smoother(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn distance(a: Rgb, b: Rgb) -> f64 {
    a.iter()
        .zip(b)
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt()
}

fn hit_of(punch: f64, sensitivity: f64) -> f64 {
    let needed = 2.6 - 1.6 * sensitivity;
    ((punch - needed) / (needed * 1.5)).clamp(0.0, 1.0)
}

fn loudness(decibels: f64, sensitivity: f64) -> f64 {
    ((decibels + 50.0 + 20.0 * sensitivity) / 40.0).clamp(0.0, 1.0)
}

struct Meter {
    decibels: f64,
    punch: f64,
    body: f64,
    last_bass: f64,
    usual_rise: f64,
}

impl Meter {
    fn read(&mut self, beat: &BeatFrame, seconds: f64) {
        let step = seconds.max(1.0 / 240.0);
        let loud = f64::from(beat.energy) / 2.2;
        let bass = f64::from(beat.bass);
        let lag = if loud > self.body { 0.01 } else { 0.08 };
        self.body += (loud - self.body) * approach(step, lag);
        self.decibels = (20.0 * self.body.max(1e-6).log10()).max(-120.0);
        let rise = (bass - self.last_bass).max(0.0) / step;
        self.last_bass = bass;
        self.usual_rise += (rise - self.usual_rise) * approach(step, 1.5);
        self.punch = if self.usual_rise > 0.01 {
            rise / self.usual_rise
        } else {
            0.0
        };
    }
}

pub struct Motion {
    meter: Meter,
    presence: f64,
    goal: f64,
    ramp: Option<Ramp>,
    kick: f64,
    level: f64,
    hushed_for: f64,
    energy: f64,
    tempo: f64,
    hits: Vec<f64>,
    is_held: bool,
    last_hit: f64,
    ripples: Vec<Ripple>,
    drift: f64,
    lap: f64,
    sway: f64,
    shown: Option<[Rgb; 2]>,
    want: [Rgb; 2],
    blend_lag: f64,
    is_blending: bool,
    dice: u64,
}

impl Motion {
    pub fn new(seed: u64) -> Self {
        Self {
            meter: Meter {
                decibels: -120.0,
                punch: 0.0,
                body: 0.0,
                last_bass: 0.0,
                usual_rise: 0.0,
            },
            presence: 0.0,
            goal: 0.0,
            ramp: None,
            kick: 0.0,
            level: 0.0,
            hushed_for: 0.0,
            energy: 1.0,
            tempo: 1.0,
            hits: Vec::new(),
            is_held: false,
            last_hit: -99.0,
            ripples: Vec::new(),
            drift: 0.0,
            lap: 0.0,
            sway: 0.0,
            shown: None,
            want: [[0.0; 3]; 2],
            blend_lag: STEP_BLEND,
            is_blending: false,
            dice: seed | 1,
        }
    }

    pub fn is_dark(&self) -> bool {
        self.presence == 0.0 && self.ramp.is_none()
    }

    pub fn set_enabled(&mut self, is_enabled: bool, now: f64) {
        let goal = if is_enabled { 1.0 } else { 0.0 };
        if goal == self.goal {
            return;
        }
        self.goal = goal;
        self.ramp = Some(Ramp {
            from: self.presence,
            to: goal,
            since: now,
            length: if goal > self.presence {
                FADE_IN
            } else {
                FADE_OUT
            },
        });
    }

    pub fn set_colors(&mut self, colors: [Hsb; 2], is_new_song: bool) {
        let want = colors.map(|color| oklab_from(rgb_from(color)));
        if distance(want[0], self.want[0]) < 1e-4 && distance(want[1], self.want[1]) < 1e-4 {
            return;
        }
        self.want = want;
        if is_new_song {
            self.blend_lag = NEW_SONG_BLEND;
        }
        self.is_blending = true;
    }

    pub fn step(
        &mut self,
        now: f64,
        seconds: f64,
        beat: &BeatFrame,
        is_playing: bool,
        look: &Look,
        tuning: &Tuning,
    ) -> Frame {
        self.run_ramp(now);
        let is_music = tuning.motion == EdgeMotion::Music;
        if is_music {
            self.hear(now, seconds, beat, look, tuning);
        } else {
            self.rest();
        }
        self.settle_energy(seconds, is_music, is_playing);
        self.mix_colors(seconds);
        self.tend_ripples(now, look, tuning);
        let speed = self.energy * look.speed;
        let push = tuning.reaction * self.kick;
        let lap = if is_music { MUSIC_LAP } else { FLOW_LAP };
        self.drift = (self.drift + seconds * (self.tempo + push) * speed * 0.6) % 1000.0;
        self.lap = (self.lap + seconds / lap * (self.tempo + 8.0 * push) * speed) % 1.0;
        self.sway = (self.sway + seconds * 3.0 * (self.tempo + 1.4 * self.kick) * speed) % TAU;
        self.fill(now, look, tuning)
    }

    pub fn frame_rate(&self, is_playing: bool, now: f64, motion: EdgeMotion) -> f64 {
        if self.ramp.is_some() {
            return 60.0;
        }
        if self.presence == 0.0 {
            return 0.0;
        }
        let is_music = motion == EdgeMotion::Music;
        let is_idle = is_music
            && !is_playing
            && self.energy == 0.0
            && self.kick < 0.001
            && self.ripples.is_empty();
        if (motion == EdgeMotion::Still || is_idle) && !self.is_blending {
            return 0.0;
        }
        if is_music && self.energy <= HUSHED && self.kick < 0.001 {
            return 15.0;
        }
        if is_music && now - self.last_hit < 1.0 {
            30.0
        } else {
            20.0
        }
    }

    fn run_ramp(&mut self, now: f64) {
        let Some(ramp) = self.ramp else {
            return;
        };
        let t = ((now - ramp.since) / ramp.length).clamp(0.0, 1.0);
        self.presence = ramp.from + (ramp.to - ramp.from) * smoother(t);
        if t >= 1.0 {
            self.ramp = None;
        }
    }

    fn settle_energy(&mut self, seconds: f64, is_music: bool, is_playing: bool) {
        let goal = if !is_music {
            1.0
        } else if !is_playing {
            0.0
        } else if self.hushed_for > 2.0 {
            HUSHED
        } else {
            1.0
        };
        let lag = if goal < self.energy { 0.6 } else { 0.3 };
        self.energy += (goal - self.energy) * approach(seconds, lag);
        if (goal - self.energy).abs() < 0.005 {
            self.energy = goal;
        }
    }

    fn hear(&mut self, now: f64, seconds: f64, beat: &BeatFrame, look: &Look, tuning: &Tuning) {
        self.meter.read(beat, seconds);
        let hit = hit_of(self.meter.punch, tuning.sensitivity);
        if hit > self.kick {
            self.kick = hit;
        } else {
            self.kick *= 1.0 - approach(seconds, 0.08 + 0.3 * tuning.smoothness);
        }
        if self.kick > 0.05 {
            self.last_hit = now;
        }
        if self.count_hit(hit, now, seconds) && look.drops {
            self.ripple(now);
        }
        let level = loudness(self.meter.decibels, tuning.sensitivity);
        let lag = if level > self.level {
            0.06
        } else {
            0.3 + 0.5 * tuning.smoothness
        };
        self.level += (level - self.level) * approach(seconds, lag);
        self.hushed_for = if self.meter.decibels < -52.0 {
            self.hushed_for + seconds
        } else {
            0.0
        };
    }

    fn rest(&mut self) {
        self.kick = 0.0;
        self.level = 0.0;
        self.hushed_for = 0.0;
        self.tempo = 1.0;
        self.hits.clear();
    }

    fn count_hit(&mut self, hit: f64, now: f64, seconds: f64) -> bool {
        let mut is_new = false;
        if hit > 0.35 && !self.is_held {
            self.is_held = true;
            is_new = true;
            self.hits.push(now);
        } else if hit < 0.12 {
            self.is_held = false;
        }
        self.hits.retain(|at| now - at <= TEMPO_WINDOW);
        let mut goal = 1.0;
        if self.hits.len() >= 3 {
            let mut gaps: Vec<f64> = self.hits.windows(2).map(|pair| pair[1] - pair[0]).collect();
            gaps.sort_by(f64::total_cmp);
            let middle = gaps[gaps.len() / 2];
            if middle > 0.0 {
                goal = (1.0 / middle / 1.7).clamp(0.6, 2.5);
            }
        }
        self.tempo += (goal - self.tempo) * approach(seconds, 2.0);
        is_new
    }

    fn tend_ripples(&mut self, now: f64, look: &Look, tuning: &Tuning) {
        let is_due = self
            .ripples
            .last()
            .is_none_or(|newest| now - newest.born >= FLOW_RIPPLE_EVERY);
        if look.drops && tuning.motion == EdgeMotion::Flow && is_due {
            self.ripple(now);
        }
        self.ripples
            .retain(|ripple| now - ripple.born <= RIPPLE_LIFE);
    }

    fn ripple(&mut self, now: f64) {
        if self
            .ripples
            .last()
            .is_some_and(|newest| now - newest.born < 0.2)
        {
            return;
        }
        let at = self.roll();
        self.ripples.push(Ripple { born: now, at });
        if self.ripples.len() > RIPPLE_SLOTS {
            self.ripples.remove(0);
        }
    }

    fn roll(&mut self) -> f64 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 7;
        self.dice ^= self.dice << 17;
        (self.dice >> 11) as f64 / (1u64 << 53) as f64
    }

    fn mix_colors(&mut self, seconds: f64) {
        let Some(shown) = self.shown.as_mut() else {
            self.shown = Some(self.want);
            self.is_blending = false;
            return;
        };
        if !self.is_blending {
            return;
        }
        let step = approach(seconds, self.blend_lag);
        for (color, want) in shown.iter_mut().zip(self.want) {
            for (channel, wanted) in color.iter_mut().zip(want) {
                *channel += (wanted - *channel) * step;
            }
        }
        let left = distance(self.want[0], shown[0]).max(distance(self.want[1], shown[1]));
        if left > 0.002 {
            return;
        }
        *shown = self.want;
        self.is_blending = false;
        self.blend_lag = STEP_BLEND;
    }

    fn fill(&self, now: f64, look: &Look, tuning: &Tuning) -> Frame {
        let is_music = tuning.motion == EdgeMotion::Music;
        let is_still = tuning.motion == EdgeMotion::Still;
        let reaction = if is_music { tuning.reaction } else { 0.0 };
        let lively = if is_music {
            (0.5 + 1.5 * self.kick).min(1.8) * self.energy
        } else {
            1.0
        };
        let sparkle = if is_still {
            0.0
        } else {
            tuning.particles * lively
        };
        let reach = if is_still { STILL_REACH } else { look.reach };
        let least = if sparkle > 0.0 { 80.0 } else { 0.0 };
        let mut drops = [-1.0; RIPPLE_SLOTS];
        let mut drop_at = [0.0; RIPPLE_SLOTS];
        for (index, ripple) in self.ripples.iter().rev().take(RIPPLE_SLOTS).enumerate() {
            drops[index] = now - ripple.born;
            drop_at[index] = ripple.at;
        }
        let [color_a, color_b] = self.shown.unwrap_or(self.want).map(rgb_from_oklab);
        Frame {
            presence: self.presence,
            pulse: 1.0 - 0.35 * reaction
                + 0.35 * reaction * self.level
                + 0.8 * reaction * self.kick,
            swell: 1.0 + 0.22 * reaction * self.kick,
            wiggle: self.sway,
            head_a: self.lap,
            head_b: if look.is_twin {
                (1.5 - self.lap) % 1.0
            } else {
                (self.lap + 0.5) % 1.0
            },
            span: 0.2 + 0.5 * tuning.tail_length,
            taper: 1.5 - 0.9 * tuning.tail_length,
            drift: self.drift,
            beat: if is_music { self.kick } else { 0.0 },
            sparkle,
            band: (tuning.thickness * reach * 2.5 + 4.0).max(least),
            is_still,
            drops,
            drop_at,
            color_a,
            color_b,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f64 = 1.0 / 30.0;
    const SNAKE: Look = Look {
        is_twin: false,
        speed: 1.0,
        reach: 1.28,
        drops: false,
    };
    const RIPPLE: Look = Look {
        reach: 1.5,
        drops: true,
        ..SNAKE
    };
    const MUSIC: Tuning = Tuning {
        motion: EdgeMotion::Music,
        sensitivity: 0.5,
        reaction: 0.6,
        smoothness: 0.5,
        tail_length: 1.0,
        particles: 0.4,
        thickness: 24.0,
    };

    fn lit() -> Motion {
        let mut motion = Motion::new(7);
        motion.set_enabled(true, 0.0);
        motion
    }

    fn beat_at(time: f64, is_playing: bool) -> BeatFrame {
        if !is_playing {
            return BeatFrame::default();
        }
        BeatFrame {
            bass: if time % 0.5 < 0.06 { 0.9 } else { 0.15 },
            energy: 0.6,
            ..BeatFrame::default()
        }
    }

    fn play(
        motion: &mut Motion,
        look: &Look,
        tuning: &Tuning,
        seconds: f64,
        is_playing: bool,
    ) -> (f64, usize, Frame) {
        let mut peak = 0.0f64;
        let mut drops = 0;
        let mut frame = Frame::default();
        for index in 0..(seconds / STEP) as usize {
            let time = index as f64 * STEP;
            let beat = beat_at(time, is_playing);
            frame = motion.step(time, STEP, &beat, is_playing, look, tuning);
            peak = peak.max(frame.beat);
            drops = drops.max(frame.drops.iter().filter(|age| **age >= 0.0).count());
        }
        (peak, drops, frame)
    }

    #[test]
    fn it_fades_in_over_about_a_second() {
        let mut motion = lit();
        let half = motion.step(0.5, STEP, &beat_at(0.0, true), true, &SNAKE, &MUSIC);
        assert!(half.presence > 0.5 && half.presence < 1.0);
        let full = motion.step(1.2, STEP, &beat_at(0.0, true), true, &SNAKE, &MUSIC);
        assert_eq!(full.presence, 1.0);
    }

    #[test]
    fn it_goes_dark_after_being_turned_off() {
        let mut motion = lit();
        play(&mut motion, &SNAKE, &MUSIC, 2.0, true);
        motion.set_enabled(false, 2.0);
        assert!(!motion.is_dark());
        motion.step(3.0, STEP, &beat_at(0.0, true), true, &SNAKE, &MUSIC);
        assert!(motion.is_dark());
        assert_eq!(motion.frame_rate(true, 3.0, EdgeMotion::Music), 0.0);
    }

    #[test]
    fn it_kicks_on_bass_hits_and_drops_ripples() {
        let (peak, drops, frame) = play(&mut lit(), &RIPPLE, &MUSIC, 6.0, true);
        assert!(peak > 0.5);
        assert!(drops > 0);
        assert!(frame.sparkle > 0.0);
        assert!(frame.band >= 80.0);
    }

    #[test]
    fn it_comes_to_rest_when_paused() {
        let mut motion = lit();
        let (_, _, frame) = play(&mut motion, &SNAKE, &MUSIC, 8.0, false);
        assert_eq!(frame.presence, 1.0);
        assert_eq!(frame.sparkle, 0.0);
        assert_eq!(motion.frame_rate(false, 8.0, EdgeMotion::Music), 0.0);
    }

    #[test]
    fn it_flows_on_its_own_without_music() {
        let flow = Tuning {
            motion: EdgeMotion::Flow,
            ..MUSIC
        };
        let mut motion = lit();
        let (peak, drops, frame) = play(&mut motion, &RIPPLE, &flow, 4.0, false);
        assert!(frame.drift > 0.5);
        assert_eq!(peak, 0.0);
        assert_eq!(frame.pulse, 1.0);
        assert!(drops >= 2);
        assert_eq!(motion.frame_rate(false, 4.0, EdgeMotion::Flow), 20.0);
    }

    #[test]
    fn it_holds_still_once_lit() {
        let still = Tuning {
            motion: EdgeMotion::Still,
            ..MUSIC
        };
        let mut motion = lit();
        play(&mut motion, &SNAKE, &MUSIC, 2.0, true);
        let frame = motion.step(2.1, STEP, &beat_at(0.0, true), true, &SNAKE, &still);
        assert!(frame.is_still);
        assert_eq!(frame.sparkle, 0.0);
        assert_eq!(frame.pulse, 1.0);
        assert_eq!(motion.frame_rate(true, 2.1, EdgeMotion::Still), 0.0);
    }

    #[test]
    fn the_twins_run_opposite_ways() {
        let twin = Look {
            is_twin: true,
            ..SNAKE
        };
        let (_, _, frame) = play(&mut lit(), &twin, &MUSIC, 2.0, true);
        assert!(((frame.head_a + frame.head_b) % 1.0 - 0.5).abs() < 1e-9);
    }

    #[test]
    fn a_new_song_blends_its_colors_in() {
        let red = Hsb {
            hue: 0.0,
            saturation: 1.0,
            brightness: 1.0,
        };
        let blue = Hsb { hue: 0.66, ..red };
        let mut motion = lit();
        motion.set_colors([red, red], true);
        let first = motion.step(0.0, STEP, &beat_at(0.0, true), true, &SNAKE, &MUSIC);
        assert!(first.color_a[0] > 0.99);
        motion.set_colors([blue, blue], true);
        let middle = motion.step(STEP, 0.3, &beat_at(0.0, true), true, &SNAKE, &MUSIC);
        assert!(middle.color_a[0] > 0.1 && middle.color_a[2] > 0.1);
        let (_, _, last) = play(&mut motion, &SNAKE, &MUSIC, 8.0, true);
        assert!(last.color_a[0] < 0.05 && last.color_a[2] > 0.99);
    }
}
