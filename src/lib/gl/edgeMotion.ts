import type { BeatFrame, EdgeMotion as MotionMode } from "@shared/contract";
import type { Rgb } from "@/lib/color";
import { hsbToRgb, oklabToRgb, rgbToOklab, type Hsb } from "./edgeColors";

const FLOW_LAP = 20;
const MUSIC_LAP = 15;
const HUSHED = 0.25;
const STILL_REACH = 1.28;
const NEW_SONG_BLEND = 0.6;
const STEP_BLEND = 0.08;
const FLOW_RIPPLE_EVERY = 1.8;
const RIPPLE_LIFE = 3;
const RIPPLE_SLOTS = 4;
const FADE_IN = 0.9;
const FADE_OUT = 0.7;
const TEMPO_WINDOW = 5;

export interface MotionLook {
  isTwin: boolean;
  speed: number;
  reach: number;
  drops: boolean;
}

export interface MotionTuning {
  motion: MotionMode;
  sensitivity: number;
  reaction: number;
  smoothness: number;
  tailLength: number;
  particles: number;
  thickness: number;
}

export interface MotionFrame {
  presence: number;
  pulse: number;
  swell: number;
  wiggle: number;
  headA: number;
  headB: number;
  span: number;
  taper: number;
  drift: number;
  beat: number;
  sparkle: number;
  band: number;
  isStill: boolean;
  level: number;
  drops: number[];
  dropAt: number[];
  colorA: Rgb;
  colorB: Rgb;
}

interface Ramp {
  from: number;
  to: number;
  since: number;
  length: number;
}

interface Ripple {
  born: number;
  at: number;
}

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

const approach = (seconds: number, lag: number) => 1 - Math.exp(-seconds / lag);

const smoother = (t: number) => t * t * t * (t * (t * 6 - 15) + 10);

const distance = (a: Rgb, b: Rgb) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

export function hitOf(punch: number, sensitivity: number): number {
  const needed = 2.6 - 1.6 * sensitivity;
  return clamp((punch - needed) / (needed * 1.5), 0, 1);
}

function loudness(decibels: number, sensitivity: number): number {
  return clamp((decibels + 50 + 20 * sensitivity) / 40, 0, 1);
}

export class Meter {
  decibels = -120;
  punch = 0;
  private body = 0;
  private lastBass = 0;
  private usualRise = 0;

  read(beat: BeatFrame, seconds: number): void {
    const step = Math.max(seconds, 1 / 240);
    const loud = beat.energy / 2.2;
    this.body += (loud - this.body) * approach(step, loud > this.body ? 0.01 : 0.08);
    this.decibels = Math.max(20 * Math.log10(Math.max(this.body, 1e-6)), -120);
    const rise = Math.max(0, beat.bass - this.lastBass) / step;
    this.lastBass = beat.bass;
    this.usualRise += (rise - this.usualRise) * approach(step, 1.5);
    this.punch = this.usualRise > 0.01 ? rise / this.usualRise : 0;
  }
}

export class EdgeMotion {
  readonly frame: MotionFrame = {
    presence: 0,
    pulse: 1,
    swell: 1,
    wiggle: 0,
    headA: 0,
    headB: 0.5,
    span: 0.7,
    taper: 0.6,
    drift: 0,
    beat: 0,
    sparkle: 0,
    band: 0,
    isStill: false,
    level: 0,
    drops: [-1, -1, -1, -1],
    dropAt: [0, 0, 0, 0],
    colorA: [0, 0, 0],
    colorB: [0, 0, 0],
  };
  private meter = new Meter();
  private presence = 0;
  private goal = 0;
  private ramp: Ramp | null = null;
  private kick = 0;
  private level = 0;
  private hushedFor = 0;
  private energy = 1;
  private tempo = 1;
  private hits: number[] = [];
  private isHeld = false;
  private lastHit = -99;
  private ripples: Ripple[] = [];
  private drift = 0;
  private lap = 0;
  private sway = 0;
  private shownA: Rgb | null = null;
  private shownB: Rgb = [0, 0, 0];
  private wantA: Rgb = [0, 0, 0];
  private wantB: Rgb = [0, 0, 0];
  private blendLag = STEP_BLEND;
  private isBlending = false;

  setEnabled(isEnabled: boolean, now: number): void {
    const goal = isEnabled ? 1 : 0;
    if (goal === this.goal) return;
    this.goal = goal;
    this.ramp = {
      from: this.presence,
      to: goal,
      since: now,
      length: goal > this.presence ? FADE_IN : FADE_OUT,
    };
  }

  setColors(first: Hsb, second: Hsb, isNewSong: boolean): void {
    const wantA = rgbToOklab(hsbToRgb(first));
    const wantB = rgbToOklab(hsbToRgb(second));
    if (distance(wantA, this.wantA) < 1e-4 && distance(wantB, this.wantB) < 1e-4) return;
    this.wantA = wantA;
    this.wantB = wantB;
    if (isNewSong) this.blendLag = NEW_SONG_BLEND;
    this.isBlending = true;
  }

  step(
    now: number,
    seconds: number,
    beat: BeatFrame,
    isPlaying: boolean,
    look: MotionLook,
    tuning: MotionTuning,
  ) {
    this.runRamp(now);
    const isMusic = tuning.motion === "music";
    if (isMusic) this.hear(now, seconds, beat, look, tuning);
    else this.rest();
    this.settleEnergy(seconds, isMusic, isPlaying);
    this.mixColors(seconds);
    this.tendRipples(now, look, tuning);
    const speed = this.energy * look.speed;
    const push = tuning.reaction * this.kick;
    this.drift = (this.drift + seconds * (this.tempo + push) * speed * 0.6) % 1000;
    this.lap =
      (this.lap + (seconds / (isMusic ? MUSIC_LAP : FLOW_LAP)) * (this.tempo + 8 * push) * speed) % 1;
    this.sway = (this.sway + seconds * 3 * (this.tempo + 1.4 * this.kick) * speed) % (2 * Math.PI);
    return this.fill(now, look, tuning);
  }

  frameRate(isPlaying: boolean, now: number, motion: MotionMode): number {
    if (this.ramp) return 60;
    if (this.presence === 0) return 0;
    const isMusic = motion === "music";
    const isIdle =
      isMusic && !isPlaying && this.energy === 0 && this.kick < 0.001 && this.ripples.length === 0;
    if ((motion === "still" || isIdle) && !this.isBlending) return 0;
    if (isMusic && this.energy <= HUSHED && this.kick < 0.001) return 15;
    return isMusic && now - this.lastHit < 1 ? 30 : 20;
  }

  private runRamp(now: number): void {
    if (!this.ramp) return;
    const t = clamp((now - this.ramp.since) / this.ramp.length, 0, 1);
    this.presence = this.ramp.from + (this.ramp.to - this.ramp.from) * smoother(t);
    if (t >= 1) this.ramp = null;
  }

  private settleEnergy(seconds: number, isMusic: boolean, isPlaying: boolean): void {
    const goal = !isMusic ? 1 : !isPlaying ? 0 : this.hushedFor > 2 ? HUSHED : 1;
    this.energy += (goal - this.energy) * approach(seconds, goal < this.energy ? 0.6 : 0.3);
    if (Math.abs(goal - this.energy) < 0.005) this.energy = goal;
  }

  private hear(now: number, seconds: number, beat: BeatFrame, look: MotionLook, tuning: MotionTuning): void {
    this.meter.read(beat, seconds);
    const hit = hitOf(this.meter.punch, tuning.sensitivity);
    if (hit > this.kick) this.kick = hit;
    else this.kick *= 1 - approach(seconds, 0.08 + 0.3 * tuning.smoothness);
    if (this.kick > 0.05) this.lastHit = now;
    if (this.countHit(hit, now, seconds) && look.drops) this.ripple(now);
    const level = loudness(this.meter.decibels, tuning.sensitivity);
    this.level +=
      (level - this.level) * approach(seconds, level > this.level ? 0.06 : 0.3 + 0.5 * tuning.smoothness);
    this.hushedFor = this.meter.decibels < -52 ? this.hushedFor + seconds : 0;
  }

  private rest(): void {
    this.kick = 0;
    this.level = 0;
    this.hushedFor = 0;
    this.tempo = 1;
    this.hits = [];
  }

  private countHit(hit: number, now: number, seconds: number): boolean {
    let isNew = false;
    if (hit > 0.35 && !this.isHeld) {
      this.isHeld = true;
      isNew = true;
      this.hits.push(now);
    } else if (hit < 0.12) {
      this.isHeld = false;
    }
    this.hits = this.hits.filter((at) => now - at <= TEMPO_WINDOW);
    let goal = 1;
    if (this.hits.length >= 3) {
      const gaps = this.hits.slice(1).map((at, index) => at - this.hits[index]!);
      gaps.sort((a, b) => a - b);
      const middle = gaps[Math.floor(gaps.length / 2)]!;
      if (middle > 0) goal = clamp(1 / middle / 1.7, 0.6, 2.5);
    }
    this.tempo += (goal - this.tempo) * approach(seconds, 2);
    return isNew;
  }

  private tendRipples(now: number, look: MotionLook, tuning: MotionTuning): void {
    const newest = this.ripples.at(-1);
    const isDue = !newest || now - newest.born >= FLOW_RIPPLE_EVERY;
    if (look.drops && tuning.motion === "flow" && isDue) this.ripple(now);
    this.ripples = this.ripples.filter((ripple) => now - ripple.born <= RIPPLE_LIFE);
  }

  private ripple(now: number): void {
    const newest = this.ripples.at(-1);
    if (newest && now - newest.born < 0.2) return;
    this.ripples.push({ born: now, at: Math.random() });
    if (this.ripples.length > RIPPLE_SLOTS) this.ripples.splice(0, this.ripples.length - RIPPLE_SLOTS);
  }

  private mixColors(seconds: number): void {
    if (!this.shownA) {
      this.shownA = [...this.wantA];
      this.shownB = [...this.wantB];
      this.isBlending = false;
      return;
    }
    if (!this.isBlending) return;
    const step = approach(seconds, this.blendLag);
    for (let index = 0; index < 3; index++) {
      this.shownA[index]! += (this.wantA[index]! - this.shownA[index]!) * step;
      this.shownB[index]! += (this.wantB[index]! - this.shownB[index]!) * step;
    }
    this.isBlending = Math.max(distance(this.wantA, this.shownA), distance(this.wantB, this.shownB)) > 0.002;
    if (this.isBlending) return;
    this.shownA = [...this.wantA];
    this.shownB = [...this.wantB];
    this.blendLag = STEP_BLEND;
  }

  private fill(now: number, look: MotionLook, tuning: MotionTuning): MotionFrame {
    const frame = this.frame;
    const isMusic = tuning.motion === "music";
    const isStill = tuning.motion === "still";
    const reaction = tuning.reaction;
    frame.presence = this.presence;
    frame.pulse = isMusic
      ? 1 - 0.35 * reaction + 0.35 * reaction * this.level + 0.8 * reaction * this.kick
      : 1;
    frame.swell = isMusic ? 1 + 0.22 * reaction * this.kick : 1;
    frame.wiggle = this.sway;
    frame.headA = this.lap;
    frame.headB = look.isTwin ? (1.5 - this.lap) % 1 : (this.lap + 0.5) % 1;
    frame.span = 0.2 + 0.5 * tuning.tailLength;
    frame.taper = 1.5 - 0.9 * tuning.tailLength;
    frame.drift = this.drift;
    frame.beat = isMusic ? this.kick : 0;
    frame.level = this.level;
    frame.isStill = isStill;
    const lively = isMusic ? Math.min(0.5 + 1.5 * this.kick, 1.8) * this.energy : 1;
    frame.sparkle = isStill ? 0 : tuning.particles * lively;
    const reach = isStill ? STILL_REACH : look.reach;
    frame.band = Math.max(tuning.thickness * reach * 2.5 + 4, frame.sparkle > 0 ? 80 : 0);
    for (let index = 0; index < RIPPLE_SLOTS; index++) {
      const ripple = this.ripples[this.ripples.length - 1 - index];
      frame.drops[index] = ripple ? now - ripple.born : -1;
      frame.dropAt[index] = ripple ? ripple.at : 0;
    }
    if (this.shownA) {
      oklabToRgb(this.shownA, frame.colorA);
      oklabToRgb(this.shownB, frame.colorB);
    }
    return frame;
  }
}
