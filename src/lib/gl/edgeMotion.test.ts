import type { BeatFrame } from "@shared/contract";
import { describe, expect, it } from "vitest";
import { artworkPair } from "./edgeColors";
import { EdgeMotion, type MotionLook, type MotionTuning } from "./edgeMotion";

const snake: MotionLook = { isTwin: false, speed: 1, reach: 1.28, drops: false };
const ripple: MotionLook = { isTwin: false, speed: 1, reach: 1.5, drops: true };
const STEP = 1 / 30;
const music: MotionTuning = {
  motion: "music",
  sensitivity: 0.5,
  reaction: 0.6,
  smoothness: 0.5,
  tailLength: 1,
  particles: 0.4,
  thickness: 24,
};

function song(seconds: number, bpm: number) {
  const beat: BeatFrame = { energy: 0, bass: 0, mid: 0, high: 0, onset: false, bpm: null };
  const gap = 60 / bpm;
  return (time: number) => {
    const since = (time % gap) / gap;
    beat.bass = since < 0.12 ? 0.9 : 0.15;
    beat.energy = time < seconds ? 0.6 : 0;
    if (time >= seconds) beat.bass = 0;
    return beat;
  };
}

function play(motion: EdgeMotion, look: MotionLook, seconds: number, isPlaying = true, bpm = 120) {
  const beatAt = song(isPlaying ? seconds : 0, bpm);
  let peak = 0;
  let drops = 0;
  for (let time = 0; time < seconds; time += STEP) {
    const frame = motion.step(time, STEP, beatAt(time), isPlaying, look, music);
    peak = Math.max(peak, frame.beat);
    drops = Math.max(drops, frame.drops.filter((age) => age >= 0).length);
  }
  return { peak, drops, frame: motion.frame };
}

describe("edge motion", () => {
  it("fades in over about a second", () => {
    const motion = new EdgeMotion();
    motion.setEnabled(true, 0);
    motion.step(0.5, STEP, song(1, 120)(0), true, snake, music);
    const half = motion.frame.presence;
    motion.step(1.2, STEP, song(1, 120)(0), true, snake, music);
    expect(half).toBeGreaterThan(0.5);
    expect(half).toBeLessThan(1);
    expect(motion.frame.presence).toBe(1);
  });

  it("kicks on bass hits and drops ripples", () => {
    const motion = new EdgeMotion();
    motion.setEnabled(true, 0);
    const result = play(motion, ripple, 6);
    expect(result.peak).toBeGreaterThan(0.5);
    expect(result.drops).toBeGreaterThan(0);
    expect(result.frame.sparkle).toBeGreaterThan(0);
    expect(result.frame.band).toBeGreaterThanOrEqual(80);
  });

  it("comes to rest when paused and stops asking for frames", () => {
    const motion = new EdgeMotion();
    motion.setEnabled(true, 0);
    play(motion, snake, 8, false);
    expect(motion.frame.presence).toBe(1);
    expect(motion.frame.sparkle).toBe(0);
    expect(motion.frameRate(false, 8, "music")).toBe(0);
  });

  it("flows on its own without music and drops ripples every couple of seconds", () => {
    const motion = new EdgeMotion();
    motion.setEnabled(true, 0);
    const silence: BeatFrame = { energy: 0, bass: 0, mid: 0, high: 0, onset: false, bpm: null };
    let drops = 0;
    for (let time = 0; time < 4; time += STEP) {
      const frame = motion.step(time, STEP, silence, false, ripple, { ...music, motion: "flow" });
      drops = Math.max(drops, frame.drops.filter((age) => age >= 0).length);
    }
    expect(motion.frame.drift).toBeGreaterThan(0.5);
    expect(motion.frame.beat).toBe(0);
    expect(drops).toBeGreaterThanOrEqual(2);
    expect(motion.frameRate(false, 4, "flow")).toBe(20);
  });

  it("holds still with no sparks and no frames once lit", () => {
    const motion = new EdgeMotion();
    motion.setEnabled(true, 0);
    play(motion, snake, 2);
    const still = { ...music, motion: "still" as const };
    motion.step(2.1, STEP, song(1, 120)(0), true, snake, still);
    expect(motion.frame.isStill).toBe(true);
    expect(motion.frame.sparkle).toBe(0);
    expect(motion.frame.pulse).toBe(1);
    expect(motion.frameRate(true, 2.1, "still")).toBe(0);
  });

  it("runs the twins opposite ways", () => {
    const motion = new EdgeMotion();
    const twin: MotionLook = { ...snake, isTwin: true };
    play(motion, twin, 2);
    expect((motion.frame.headA + motion.frame.headB) % 1).toBeCloseTo(0.5, 5);
  });

  it("glows silver for grey artwork", () => {
    const [first, second] = artworkPair("#808080", "#202020");
    expect(first.saturation).toBeLessThan(0.1);
    expect(second.saturation).toBeLessThan(0.1);
    expect(first.brightness).toBe(1);
  });

  it("keeps one color when the artwork has only one", () => {
    const [first, second] = artworkPair("#ff3020", "#ff4020");
    expect(second).toEqual(first);
    expect(first.brightness).toBeGreaterThanOrEqual(0.92);
  });
});
