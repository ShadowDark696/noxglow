import type { BeatFrame, EdgeMotion as MotionMode } from "@shared/contract";
import type { Rgb } from "@/lib/color";
import { hsbToRgb, oklabToRgb, rgbToOklab, type Hsb } from "./edgeColors";

const LAP = 22;
const MUSIC_LAP = 16;
const QUIET_DRIFT = 0.25;
const STILL_REACH = 1.28;
const SONG_BLEND = 0.7;
const STEP_BLEND = 0.06;
const FLOW_DROP_GAP = 1.9;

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

interface Fade {
  from: number;
  to: number;
  start: number;
  duration: number;
}

interface Drop {
  born: number;
  at: number;
}

const clamp = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

const ease = (seconds: number, time: number) => 1 - Math.exp(-seconds / time);

export function hitOf(punch: number, sensitivity: number): number {
  const threshold = 1.45 - 0.45 * sensitivity;
  return clamp((punch - threshold) / threshold, 0, 1) ** 0.75;
}

function levelOf(decibels: number, sensitivity: number): number {
  const floor = -40 - 25 * sensitivity;
  return clamp((decibels - floor) / 38, 0, 1);
}

function eased(fade: Fade, progress: number): number {
  if (fade.to > fade.from) return 1 - (1 - progress) ** 3;
  return progress < 0.5 ? 4 * progress ** 3 : 1 - (-2 * progress + 2) ** 3 / 2;
}

const gap = (a: Rgb, b: Rgb) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

export class Meter {
  decibels = -120;
  punch = 0;
  private envelope = 0;
  private bassNow = 0;
  private bassUsual = 0;

  read(beat: BeatFrame, seconds: number): void {
    const rms = beat.energy / 2.2;
    this.envelope += (rms - this.envelope) * ease(seconds, rms > this.envelope ? 0.005 : 0.05);
    this.bassNow += (beat.bass - this.bassNow) * ease(seconds, beat.bass > this.bassNow ? 0.004 : 0.06);
    this.bassUsual += (beat.bass - this.bassUsual) * ease(seconds, 1.2);
    this.decibels = Math.max(20 * Math.log10(Math.max(this.envelope, 1e-6)), -120);
    this.punch = this.bassUsual > 0.0005 ? this.bassNow / this.bassUsual : 0;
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
    span: 0.72,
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
  private target = 0;
  private fade: Fade | null = null;
  private kick = 0;
  private level = 0;
  private quietFor = 0;
  private liveliness = 1;
  private tempo = 1;
  private onsets: number[] = [];
  private beatHeld = false;
  private lastBeat = -99;
  private drops: Drop[] = [];
  private drift = 0;
  private travel = 0;
  private wiggle = 0;
  private shownA: Rgb | null = null;
  private shownB: Rgb = [0, 0, 0];
  private wantA: Rgb = [0, 0, 0];
  private wantB: Rgb = [0, 0, 0];
  private blendTime = STEP_BLEND;
  private isBlending = false;

  setEnabled(isEnabled: boolean, now: number): void {
    const value = isEnabled ? 1 : 0;
    if (value === this.target) return;
    this.target = value;
    this.fade = { from: this.presence, to: value, start: now, duration: value > this.presence ? 1.1 : 0.8 };
  }

  setColors(first: Hsb, second: Hsb, isNewSong: boolean): void {
    const wantA = rgbToOklab(hsbToRgb(first));
    const wantB = rgbToOklab(hsbToRgb(second));
    if (gap(wantA, this.wantA) < 1e-4 && gap(wantB, this.wantB) < 1e-4) return;
    this.wantA = wantA;
    this.wantB = wantB;
    if (isNewSong) this.blendTime = SONG_BLEND;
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
    this.advanceFade(now);
    const isMusic = tuning.motion === "music";
    if (isMusic) this.listen(now, seconds, beat, look, tuning);
    else this.forget();
    const calm = !isMusic ? 1 : !isPlaying ? 0 : this.quietFor > 2.5 ? QUIET_DRIFT : 1;
    this.liveliness += (calm - this.liveliness) * ease(seconds, calm < this.liveliness ? 0.9 : 0.35);
    if (Math.abs(calm - this.liveliness) < 0.005) this.liveliness = calm;
    this.blend(seconds);
    this.followDrops(now, look, tuning);
    const lively = this.liveliness * look.speed;
    const reaction = tuning.reaction;
    this.drift = (this.drift + seconds * (this.tempo + 1.2 * reaction * this.kick) * lively * 0.6) % 1000;
    const pace = (this.tempo + 10 * reaction * this.kick) * lively;
    this.travel = (this.travel + (seconds / (isMusic ? MUSIC_LAP : LAP)) * pace) % 1;
    const sway = seconds * 3 * (this.tempo + 1.5 * this.kick) * lively;
    this.wiggle = (this.wiggle + sway) % (2 * Math.PI);
    return this.fill(now, look, tuning);
  }

  frameRate(isPlaying: boolean, now: number, motion: MotionMode): number {
    if (this.fade) return 60;
    if (this.presence === 0) return 0;
    const isMusic = motion === "music";
    const isResting =
      isMusic && !isPlaying && this.liveliness === 0 && this.kick < 0.001 && this.drops.length === 0;
    if ((motion === "still" || isResting) && !this.isBlending) return 0;
    if (isMusic && this.liveliness <= QUIET_DRIFT && this.kick < 0.001) return 15;
    return isMusic && now - this.lastBeat < 1 ? 30 : 20;
  }

  private advanceFade(now: number): void {
    if (!this.fade) return;
    const progress = clamp((now - this.fade.start) / this.fade.duration, 0, 1);
    this.presence = this.fade.from + (this.fade.to - this.fade.from) * eased(this.fade, progress);
    if (progress >= 1) this.fade = null;
  }

  private listen(
    now: number,
    seconds: number,
    beat: BeatFrame,
    look: MotionLook,
    tuning: MotionTuning,
  ): void {
    this.meter.read(beat, seconds);
    const hit = hitOf(this.meter.punch, tuning.sensitivity);
    const smooth = tuning.smoothness;
    const landing = hit > this.kick ? 0.004 + 0.016 * smooth : 0.06 + 0.28 * smooth;
    this.kick += (hit - this.kick) * ease(seconds, landing);
    if (this.kick > 0.05) this.lastBeat = now;
    if (this.followTempo(hit, now, seconds) && look.drops) this.drop(now);
    const level = levelOf(this.meter.decibels, tuning.sensitivity);
    const easing = level > this.level ? 0.05 : 0.4 + 0.6 * smooth;
    this.level += (level - this.level) * ease(seconds, easing);
    this.quietFor = this.meter.decibels < -55 ? this.quietFor + seconds : 0;
  }

  private forget(): void {
    this.kick = 0;
    this.level = 0;
    this.quietFor = 0;
    this.tempo = 1;
    this.onsets = [];
  }

  private followTempo(hit: number, now: number, seconds: number): boolean {
    let isLanding = false;
    if (hit > 0.3 && !this.beatHeld) {
      this.beatHeld = true;
      isLanding = true;
      this.onsets.push(now);
    } else if (hit < 0.1) {
      this.beatHeld = false;
    }
    this.onsets = this.onsets.filter((onset) => now - onset <= 6);
    let wanted = 1;
    const first = this.onsets[0];
    const last = this.onsets.at(-1);
    if (this.onsets.length >= 3 && first !== undefined && last !== undefined && last > first) {
      wanted = clamp((this.onsets.length - 1) / (last - first) / 1.6, 0.6, 2.6);
    }
    this.tempo += (wanted - this.tempo) * ease(seconds, 1.6);
    return isLanding;
  }

  private followDrops(now: number, look: MotionLook, tuning: MotionTuning): void {
    const last = this.drops.at(-1);
    if (look.drops && tuning.motion === "flow" && (!last || now - last.born >= FLOW_DROP_GAP)) this.drop(now);
    this.drops = this.drops.filter((drop) => now - drop.born <= 3.2);
  }

  private drop(now: number): void {
    const last = this.drops.at(-1);
    if (last && now - last.born < 0.18) return;
    this.drops.push({ born: now, at: Math.random() });
    if (this.drops.length > 4) this.drops.splice(0, this.drops.length - 4);
  }

  private blend(seconds: number): void {
    if (!this.shownA) {
      this.shownA = [...this.wantA];
      this.shownB = [...this.wantB];
      this.isBlending = false;
      return;
    }
    if (!this.isBlending) return;
    const step = ease(seconds, this.blendTime);
    for (let index = 0; index < 3; index++) {
      this.shownA[index]! += (this.wantA[index]! - this.shownA[index]!) * step;
      this.shownB[index]! += (this.wantB[index]! - this.shownB[index]!) * step;
    }
    this.isBlending = Math.max(gap(this.wantA, this.shownA), gap(this.wantB, this.shownB)) > 0.002;
    if (this.isBlending) return;
    this.shownA = [...this.wantA];
    this.shownB = [...this.wantB];
    this.blendTime = STEP_BLEND;
  }

  private fill(now: number, look: MotionLook, tuning: MotionTuning): MotionFrame {
    const frame = this.frame;
    const isMusic = tuning.motion === "music";
    const isStill = tuning.motion === "still";
    const reaction = tuning.reaction;
    const beating = Math.min(0.55 + 1.6 * this.kick, 1.8);
    frame.presence = this.presence;
    frame.pulse = isMusic ? 1 - 0.4 * reaction + 0.4 * reaction * this.level + 0.9 * reaction * this.kick : 1;
    frame.swell = isMusic ? 1 + 0.25 * reaction * this.kick : 1;
    frame.wiggle = this.wiggle;
    frame.headA = this.travel;
    frame.headB = look.isTwin ? (1.5 - this.travel) % 1 : (this.travel + 0.5) % 1;
    frame.span = 0.18 + 0.54 * tuning.tailLength;
    frame.taper = 1.6 - tuning.tailLength;
    frame.drift = this.drift;
    frame.beat = isMusic ? this.kick : 0;
    frame.level = this.level;
    frame.isStill = isStill;
    frame.sparkle = isStill ? 0 : tuning.particles * (isMusic ? beating * this.liveliness : 1);
    const reach = isStill ? STILL_REACH : look.reach;
    frame.band = Math.max(tuning.thickness * reach * 2.6, frame.sparkle > 0 ? 80 : 0);
    for (let index = 0; index < 4; index++) {
      const drop = this.drops[this.drops.length - 1 - index];
      frame.drops[index] = drop ? now - drop.born : -1;
      frame.dropAt[index] = drop ? drop.at : 0;
    }
    if (this.shownA) {
      oklabToRgb(this.shownA, frame.colorA);
      oklabToRgb(this.shownB, frame.colorB);
    }
    return frame;
  }
}
