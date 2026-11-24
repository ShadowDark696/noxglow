import { describe, expect, it } from "vitest";
import { createClock, hardSync, stepClock } from "./clock";

describe("lyric clock", () => {
  it("runs freely between samples", () => {
    const clock = createClock();
    stepClock(clock, 10_000, false, 0);
    expect(stepClock(clock, Number.NaN, false, 500)).toBe(10_500);
  });

  it("blends small forward drift instead of snapping", () => {
    const clock = createClock();
    stepClock(clock, 10_000, false, 0);
    const value = stepClock(clock, 10_400, false, 100);
    expect(value).toBeGreaterThan(10_100);
    expect(value).toBeLessThan(10_400);
  });

  it("snaps on a seek", () => {
    const clock = createClock();
    stepClock(clock, 10_000, false, 0);
    expect(stepClock(clock, 60_000, false, 16)).toBe(60_000);
  });

  it("never steps backwards on jitter", () => {
    const clock = createClock();
    stepClock(clock, 10_000, false, 0);
    stepClock(clock, Number.NaN, false, 300);
    expect(stepClock(clock, 10_100, false, 316)).toBeGreaterThanOrEqual(10_300);
  });

  it("honors a hard sync backwards", () => {
    const clock = createClock();
    stepClock(clock, 10_000, false, 0);
    hardSync(clock, 2_000);
    expect(stepClock(clock, 2_000, false, 16)).toBe(2_000);
  });

  it("sheds small backward drift without stepping back", () => {
    const clock = createClock();
    stepClock(clock, 10_000, false, 0);
    let previous = 10_000;
    let value = previous;
    for (let now = 16; now <= 8_000; now += 16) {
      value = stepClock(clock, 10_000 + now - 900, false, now);
      expect(value).toBeGreaterThanOrEqual(previous);
      previous = value;
    }
    expect(value - (10_000 + 8_000 - 900)).toBeLessThanOrEqual(180);
  });
});
