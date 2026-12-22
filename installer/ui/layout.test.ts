import { describe, expect, it } from "vitest";
import { between, follow, lineAt, linePlace, lockup, stagePlace, swing } from "./layout";

describe("lockup", () => {
  it("keeps the wordmark centered with the moon between its letters", () => {
    const place = lockup(1920, 1080, 0.8, 2.9);
    const end = place.rest + 2.9 * place.size;
    expect(place.start + end).toBeCloseTo(1920);
    expect(place.moon.x - place.moon.radius).toBeGreaterThan(place.start + 0.8 * place.size);
    expect(place.moon.x + place.moon.radius).toBeLessThan(place.rest);
  });

  it("fits short and wide screens", () => {
    for (const [width, height] of [
      [1366, 768],
      [3440, 1440],
      [1080, 1920],
    ] as const) {
      const place = lockup(width, height, 0.8, 2.9);
      expect(place.start).toBeGreaterThan(0);
      expect(place.moon.y - place.moon.radius).toBeGreaterThan(0);
    }
  });
});

describe("lineAt", () => {
  it("walks the four lines in order", () => {
    expect([0, 0.08, 0.5, 0.8, 0.96, 1].map((value) => lineAt(value).index)).toEqual([0, 1, 1, 2, 3, 3]);
    expect(lineAt(0.44).fill).toBeCloseTo(0.5);
    expect(lineAt(1).fill).toBe(1);
  });
});

describe("linePlace", () => {
  it("leaves clear space between the moon and the letters", () => {
    for (const [width, height] of [
      [1366, 768],
      [1920, 1080],
      [3440, 1440],
      [1080, 1920],
    ] as const) {
      const moon = stagePlace(width, height);
      const line = linePlace(width, height);
      expect(line.baseline - line.size - (moon.y + moon.radius)).toBeGreaterThan(0);
    }
  });
});

describe("motion", () => {
  it("travels from one spot to the other", () => {
    const from = { x: 0, y: 0, radius: 10 };
    const to = stagePlace(1000, 600);
    expect(between(from, to, swing(0))).toEqual(from);
    expect(between(from, to, swing(1))).toEqual(to);
  });

  it("approaches without overshooting", () => {
    expect(follow(0, 1, 16, 5)).toBeGreaterThan(0);
    expect(follow(0, 1, 5000, 5)).toBeLessThanOrEqual(1);
  });
});
