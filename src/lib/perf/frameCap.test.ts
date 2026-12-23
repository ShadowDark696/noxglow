import { describe, expect, it } from "vitest";
import { frameCapValue, frameIntervalMs, takeFrame, timerDelayMs } from "./frameCap";

function countDraws(cap: unknown, refreshMs: number, durationMs: number): number {
  const interval = frameIntervalMs(cap);
  let due = 0;
  let draws = 0;
  for (let now = refreshMs; now <= durationMs; now += refreshMs) {
    const frame = takeFrame(due, now, interval);
    due = frame.due;
    if (frame.draw) draws += 1;
  }
  return draws;
}

describe("frame cap", () => {
  it("accepts only 30, 60 and 120 and falls back to 60", () => {
    expect(frameCapValue(30)).toBe(30);
    expect(frameCapValue(120)).toBe(120);
    expect(frameCapValue(60)).toBe(60);
    expect(frameCapValue(undefined)).toBe(60);
    expect(frameCapValue(45)).toBe(60);
    expect(frameCapValue("120")).toBe(60);
  });

  it("turns a cap into a frame interval in milliseconds", () => {
    expect(frameIntervalMs(30)).toBeCloseTo(33.333, 2);
    expect(frameIntervalMs(60)).toBeCloseTo(16.667, 2);
    expect(frameIntervalMs(120)).toBeCloseTo(8.333, 2);
  });

  it("draws the first frame at once and then waits for the interval", () => {
    const first = takeFrame(0, 100, 1000 / 30);
    expect(first.draw).toBe(true);
    expect(first.due).toBeCloseTo(133.333, 2);
    const early = takeFrame(first.due, 116.667, 1000 / 30);
    expect(early.draw).toBe(false);
    expect(early.due).toBe(first.due);
    const later = takeFrame(first.due, 133.333, 1000 / 30);
    expect(later.draw).toBe(true);
    expect(later.due).toBeCloseTo(166.667, 2);
  });

  it("keeps every frame on a 60 Hz screen with a 60 cap", () => {
    expect(countDraws(60, 1000 / 60, 1000)).toBe(60);
  });

  it("halves the frames on a 60 Hz screen with a 30 cap", () => {
    expect(countDraws(30, 1000 / 60, 1000)).toBe(30);
  });

  it("holds near 60 frames per second on a 144 Hz screen", () => {
    const draws = countDraws(60, 1000 / 144, 1000);
    expect(draws).toBeGreaterThanOrEqual(58);
    expect(draws).toBeLessThanOrEqual(62);
  });

  it("holds near 30 frames per second on a 144 Hz screen", () => {
    const draws = countDraws(30, 1000 / 144, 1000);
    expect(draws).toBeGreaterThanOrEqual(28);
    expect(draws).toBeLessThanOrEqual(31);
  });

  it("sleeps on a timer only when at least one screen refresh would be wasted", () => {
    expect(timerDelayMs(1000 / 60)).toBe(0);
    expect(timerDelayMs(-5)).toBe(0);
    expect(timerDelayMs(1000 / 30)).toBeGreaterThan(1000 / 60);
    expect(timerDelayMs(1000 / 30)).toBeLessThan(1000 / 30);
  });

  it("draws once after a long pause without looping over the lost time", () => {
    const start = takeFrame(0, 0, 1000 / 60);
    const resumed = takeFrame(start.due, 600_000, 1000 / 60);
    expect(resumed.draw).toBe(true);
    expect(resumed.due).toBeGreaterThan(600_000);
    expect(resumed.due).toBeLessThan(600_100);
  });
});
