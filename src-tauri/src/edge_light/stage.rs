use super::colors::{artwork_pair, hsb_of, Hsb};
use super::gpu::{Gpu, Surface, Uniforms};
use super::motion::{Frame, Look, Motion, Tuning};
use super::shaders;
use crate::contract::{
    BeatFrame, EdgeColorMode, EdgeMotion, EdgePlace, EdgeSettings, EdgeStyle, Palette,
    PerformanceSettings, PowerState,
};
use std::collections::HashMap;
use std::f64::consts::PI;
use windows::core::Result;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{ShowWindowAsync, SW_HIDE, SW_SHOWNOACTIVATE};

const EMBER_SPACING: f64 = 34.0;
const EARLY: f64 = 0.002;
const PRIMARY: &str = "#8a8f98";
const ACCENT: &str = "#ff7ad9";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub style: EdgeStyle,
    pub place: EdgePlace,
    pub tuning: Tuning,
    pub speed: f64,
    pub glow: f64,
    pub colors: [Hsb; 2],
    pub is_artwork: bool,
    pub is_halved: bool,
    pub cap: f64,
    pub is_playing: bool,
    pub is_hidden: bool,
}

impl Paint {
    pub fn new(
        edge: &EdgeSettings,
        performance: &PerformanceSettings,
        power: &PowerState,
        palette: Option<&Palette>,
        is_playing: bool,
    ) -> Self {
        let is_held = performance.still_in_low_power && power.energy_saver;
        let is_artwork = edge.color_mode == EdgeColorMode::Artwork;
        let custom = |index: usize| {
            let color = edge.custom_colors.get(index).map(String::as_str);
            color.filter(|_| !is_artwork)
        };
        let primary = custom(0).unwrap_or(palette.map_or(PRIMARY, |palette| &palette.primary));
        let accent = custom(1).unwrap_or(palette.map_or(ACCENT, |palette| &palette.accent));
        let [first, second] = if is_artwork {
            artwork_pair(primary, accent)
        } else {
            [hsb_of(primary), hsb_of(accent)]
        };
        Self {
            style: edge.style,
            place: edge.place,
            tuning: Tuning {
                motion: if is_held {
                    EdgeMotion::Still
                } else {
                    edge.motion
                },
                sensitivity: edge.sensitivity,
                reaction: edge.reaction,
                smoothness: edge.smoothness,
                tail_length: edge.tail_length,
                particles: edge.particles,
                thickness: edge.thickness,
            },
            speed: edge.speed,
            glow: edge.glow,
            colors: [first, if edge.two_colors { second } else { first }],
            is_artwork,
            is_halved: performance.edge_half_res,
            cap: if performance.fps_cap == 30 {
                30.0
            } else {
                60.0
            },
            is_playing,
            is_hidden: performance.hide_on_fullscreen && power.fullscreen_app
                || performance.rest_when_away && power.away,
        }
    }

    fn shown_style(&self) -> EdgeStyle {
        if self.tuning.motion == EdgeMotion::Still && shaders::is_scene(self.style) {
            EdgeStyle::Snake
        } else {
            self.style
        }
    }

    fn look(&self) -> Look {
        Look {
            is_twin: self.style == EdgeStyle::Twin,
            speed: self.speed,
            reach: shaders::reach(self.style),
            drops: shaders::drops(self.style),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    pub id: String,
    pub window: isize,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
    pub is_lit: bool,
}

struct Pane {
    window: isize,
    surface: Surface,
    motion: Motion,
    peaks: [f64; 3],
    last_step: f64,
    is_shown: bool,
}

fn buffer_size(screen: &Screen, is_halved: bool) -> (u32, u32) {
    let shrink = |side: u32| if is_halved { side.div_ceil(2) } else { side }.max(2);
    (shrink(screen.width), shrink(screen.height))
}

fn ember_slots(width: f64, height: f64) -> u32 {
    let bend = width.min(height) * 0.2;
    let total = 2.0 * (width + height - 4.0 * bend) + 2.0 * PI * bend;
    (total / EMBER_SPACING).floor().max(4.0) as u32
}

impl Pane {
    fn new(gpu: &Gpu, screen: &Screen, is_halved: bool, seed: u64) -> Result<Self> {
        Ok(Self {
            window: screen.window,
            surface: Self::surface(gpu, screen, is_halved)?,
            motion: Motion::new(seed),
            peaks: [0.2, 0.08, 0.04],
            last_step: 0.0,
            is_shown: false,
        })
    }

    fn surface(gpu: &Gpu, screen: &Screen, is_halved: bool) -> Result<Surface> {
        let window = HWND(std::ptr::with_exposed_provenance_mut(
            screen.window as usize,
        ));
        let size = buffer_size(screen, is_halved);
        Surface::new(gpu, window, size, if is_halved { 2.0 } else { 1.0 })
    }

    fn fit(&mut self, gpu: &Gpu, screen: &Screen, is_halved: bool) -> Result<()> {
        if self.window == screen.window && self.surface.size() == buffer_size(screen, is_halved) {
            return Ok(());
        }
        self.surface = Self::surface(gpu, screen, is_halved)?;
        if self.window != screen.window {
            self.window = screen.window;
            self.is_shown = false;
        }
        Ok(())
    }

    fn show(&mut self, is_shown: bool) {
        if self.is_shown == is_shown {
            return;
        }
        self.is_shown = is_shown;
        let window = HWND(std::ptr::with_exposed_provenance_mut(self.window as usize));
        let command = if is_shown { SW_SHOWNOACTIVATE } else { SW_HIDE };
        unsafe {
            let _ = ShowWindowAsync(window, command);
        }
    }

    fn levels(&mut self, beat: &BeatFrame, seconds: f64) -> [f32; 3] {
        let fade = (-seconds * 1.1).exp();
        let bands = [(beat.bass, 0.08), (beat.mid, 0.03), (beat.high, 0.015)];
        let mut levels = [0.0; 3];
        for ((level, peak), (value, floor)) in levels.iter_mut().zip(&mut self.peaks).zip(bands) {
            let value = f64::from(value);
            *peak = value.max(*peak * fade).max(floor);
            *level = (value / *peak).min(1.0) as f32;
        }
        levels
    }

    fn uniforms(
        &self,
        paint: &Paint,
        screen: &Screen,
        frame: &Frame,
        levels: [f32; 3],
        now: f64,
    ) -> Uniforms {
        let (width, height) = self.surface.size();
        let scale = screen.scale * if paint.is_halved { 0.5 } else { 1.0 };
        let presence = if paint.style == EdgeStyle::Ticker {
            frame.presence * 0.47
        } else {
            frame.presence
        };
        Uniforms {
            drops: frame.drops.map(|value| value as f32),
            drop_at: frame.drop_at.map(|value| value as f32),
            color_a: frame.color_a.map(|value| value as f32),
            time: (now % 3600.0) as f32,
            color_b: frame.color_b.map(|value| value as f32),
            intensity: presence as f32,
            resolution: [width as f32, height as f32],
            thickness: (paint.tuning.thickness * scale) as f32,
            glow: paint.glow as f32,
            place: match paint.place {
                EdgePlace::All => 0.0,
                EdgePlace::Bottom => 1.0,
                EdgePlace::Top => 2.0,
                EdgePlace::Corners => 3.0,
            },
            scale: scale as f32,
            drift: frame.drift as f32,
            beat: frame.beat as f32,
            pulse: frame.pulse as f32,
            swell: frame.swell as f32,
            head_a: frame.head_a as f32,
            head_b: frame.head_b as f32,
            span: frame.span as f32,
            taper: frame.taper as f32,
            wiggle: frame.wiggle as f32,
            look: if paint.shown_style() == EdgeStyle::Twin {
                1.0
            } else {
                0.0
            },
            band: frame.band as f32,
            sparkle: frame.sparkle as f32,
            still: if frame.is_still { 1.0 } else { 0.0 },
            style: shaders::classic_index(paint.style),
            bass: levels[0],
            mid: levels[1],
            high: levels[2],
            spare: 0.0,
        }
    }

    fn draw(
        &mut self,
        gpu: &Gpu,
        paint: &Paint,
        screen: &Screen,
        beat: &BeatFrame,
        now: f64,
        is_woken: bool,
    ) -> Result<Option<f64>> {
        self.motion.set_enabled(screen.is_lit, now);
        self.motion.set_colors(paint.colors, paint.is_artwork);
        if self.motion.is_dark() {
            self.show(false);
            return Ok(None);
        }
        let motion = paint.tuning.motion;
        let rate = self.motion.frame_rate(paint.is_playing, now, motion);
        let elapsed = now - self.last_step;
        if !is_woken && rate > 0.0 {
            let left = 1.0 / rate.min(paint.cap) - elapsed;
            if left > EARLY {
                return Ok(Some(left));
            }
        }
        self.last_step = now;
        let seconds = elapsed.clamp(0.0, 0.1);
        let look = paint.look();
        let frame = self
            .motion
            .step(now, seconds, beat, paint.is_playing, &look, &paint.tuning);
        let levels = self.levels(beat, seconds);
        let uniforms = self.uniforms(paint, screen, &frame, levels, now);
        let slots = ember_slots(
            f64::from(screen.width) / screen.scale,
            f64::from(screen.height) / screen.scale,
        );
        let embers = if frame.sparkle > 0.0 { slots } else { 0 };
        gpu.draw(&mut self.surface, paint.shown_style(), &uniforms, embers)?;
        self.show(!self.motion.is_dark());
        let next = self.motion.frame_rate(paint.is_playing, now, motion);
        Ok((next > 0.0).then(|| 1.0 / next.min(paint.cap)))
    }
}

pub struct Stage {
    gpu: Gpu,
    panes: HashMap<String, Pane>,
}

impl Stage {
    pub fn new() -> Result<Self> {
        Ok(Self {
            gpu: Gpu::new()?,
            panes: HashMap::new(),
        })
    }

    pub fn draw(
        &mut self,
        paint: &Paint,
        screens: &[Screen],
        beat: &BeatFrame,
        now: f64,
        is_woken: bool,
    ) -> Result<Option<f64>> {
        self.panes
            .retain(|id, _| screens.iter().any(|screen| screen.id == *id));
        if paint.is_hidden {
            for pane in self.panes.values_mut() {
                pane.show(false);
            }
            return Ok(None);
        }
        self.gpu.ready(paint.shown_style())?;
        let mut soonest: Option<f64> = None;
        for (index, screen) in screens.iter().enumerate() {
            if !self.panes.contains_key(&screen.id) {
                if !screen.is_lit {
                    continue;
                }
                let seed = (now * 1e6) as u64 ^ ((index as u64 + 1) << 32);
                let pane = Pane::new(&self.gpu, screen, paint.is_halved, seed)?;
                self.panes.insert(screen.id.clone(), pane);
            }
            let Some(pane) = self.panes.get_mut(&screen.id) else {
                continue;
            };
            pane.fit(&self.gpu, screen, paint.is_halved)?;
            let wait = pane.draw(&self.gpu, paint, screen, beat, now, is_woken)?;
            soonest = match (soonest, wait) {
                (Some(first), Some(second)) => Some(first.min(second)),
                (first, second) => first.or(second),
            };
        }
        Ok(soonest)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::contract::Settings;

    pub const STYLES: [EdgeStyle; 31] = [
        EdgeStyle::Neon,
        EdgeStyle::Aura,
        EdgeStyle::Line,
        EdgeStyle::Pulse,
        EdgeStyle::Comet,
        EdgeStyle::Equalizer,
        EdgeStyle::Rainbow,
        EdgeStyle::Corners,
        EdgeStyle::DoubleNeon,
        EdgeStyle::Snake,
        EdgeStyle::Twin,
        EdgeStyle::Lava,
        EdgeStyle::Fireflies,
        EdgeStyle::Ripple,
        EdgeStyle::Breath,
        EdgeStyle::Led,
        EdgeStyle::Leaks,
        EdgeStyle::Smoke,
        EdgeStyle::Fire,
        EdgeStyle::Rain,
        EdgeStyle::Lightning,
        EdgeStyle::Fireworks,
        EdgeStyle::Hearts,
        EdgeStyle::Bubbles,
        EdgeStyle::Stars,
        EdgeStyle::Confetti,
        EdgeStyle::Notes,
        EdgeStyle::Petals,
        EdgeStyle::Butterflies,
        EdgeStyle::Snow,
        EdgeStyle::Ticker,
    ];

    fn paint(change: impl FnOnce(&mut Settings, &mut PowerState)) -> Paint {
        let mut settings = Settings::default();
        let mut power = PowerState::default();
        change(&mut settings, &mut power);
        Paint::new(&settings.edge, &settings.performance, &power, None, true)
    }

    #[test]
    fn saving_energy_holds_the_light_still() {
        let held = paint(|settings, power| {
            settings.edge.style = EdgeStyle::Fire;
            settings.edge.motion = EdgeMotion::Music;
            power.energy_saver = true;
        });
        assert_eq!(held.tuning.motion, EdgeMotion::Still);
        assert_eq!(held.shown_style(), EdgeStyle::Snake);
    }

    #[test]
    fn a_fullscreen_app_hides_the_light_only_when_asked() {
        let hidden = |wanted: bool| {
            paint(move |settings, power| {
                settings.performance.hide_on_fullscreen = wanted;
                power.fullscreen_app = true;
            })
            .is_hidden
        };
        assert!(hidden(true));
        assert!(!hidden(false));
    }

    #[test]
    fn custom_colors_are_taken_as_they_are() {
        let custom = paint(|settings, _| {
            settings.edge.color_mode = EdgeColorMode::Custom;
            settings.edge.custom_colors = vec!["#102030".into(), "#ff0000".into()];
            settings.edge.two_colors = true;
        });
        assert_eq!(custom.colors, [hsb_of("#102030"), hsb_of("#ff0000")]);
        let single = paint(|settings, _| {
            settings.edge.color_mode = EdgeColorMode::Custom;
            settings.edge.custom_colors = vec!["#102030".into(), "#ff0000".into()];
            settings.edge.two_colors = false;
        });
        assert_eq!(single.colors[0], single.colors[1]);
    }

    #[test]
    fn half_resolution_rounds_up() {
        let screen = Screen {
            id: "0".into(),
            window: 0,
            width: 1367,
            height: 768,
            scale: 1.0,
            is_lit: true,
        };
        assert_eq!(buffer_size(&screen, true), (684, 384));
        assert_eq!(buffer_size(&screen, false), (1367, 768));
    }

    #[test]
    fn there_is_an_ember_slot_every_few_pixels() {
        assert_eq!(ember_slots(1920.0, 1080.0), 165);
        assert_eq!(ember_slots(1.0, 1.0), 4);
    }
}
