import { describe, expect, it } from "vitest";
import { lensFor, lensPixels } from "./lens";

function pixelAt(width: number, height: number, x: number, y: number): [number, number] {
  const pixels = lensPixels(lensFor(width, height, 20, 80));
  const at = (y * width + x) * 4;
  return [pixels[at]!, pixels[at + 1]!];
}

describe("lensPixels", () => {
  it("leaves the middle untouched", () => {
    expect(pixelAt(200, 100, 100, 50)).toEqual([128, 128]);
  });

  it("pulls every edge inwards", () => {
    expect(pixelAt(200, 100, 0, 50)[0]).toBeGreaterThan(200);
    expect(pixelAt(200, 100, 199, 50)[0]).toBeLessThan(60);
    expect(pixelAt(200, 100, 100, 0)[1]).toBeGreaterThan(200);
    expect(pixelAt(200, 100, 100, 99)[1]).toBeLessThan(60);
  });

  it("never shifts a thin pill further than its height", () => {
    const lens = lensFor(524, 28, 999, 80);
    expect(lens.radius).toBe(14);
    expect(lens.strength * 80).toBeLessThan(28);
  });
});
