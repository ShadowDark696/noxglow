import { describe, expect, it } from "vitest";
import { BEND, BREAK, ROW, bendAt, layOut } from "./orbit";

describe("settings orbit", () => {
  it("leaves a gap only where the block changes", () => {
    const { height, stops } = layOut([0, 0, 1]);
    expect(height).toBe(ROW * 3 + BREAK);
    expect(stops[1]!.y - stops[0]!.y).toBe(ROW);
    expect(stops[2]!.y - stops[1]!.y).toBe(ROW + BREAK);
  });

  it("bends out at both ends and touches zero in the middle", () => {
    expect(bendAt(0, 400)).toBe(BEND);
    expect(bendAt(400, 400)).toBe(BEND);
    expect(bendAt(200, 400)).toBe(0);
  });

  it("moves forward along the path and stays inside it", () => {
    const { stops } = layOut([0, 0, 0, 0, 1, 1, 1, 2, 2]);
    const travelled = stops.map((stop) => stop.travelled);
    expect([...travelled].sort((a, b) => a - b)).toEqual(travelled);
    expect(travelled[0]).toBeGreaterThan(0);
    expect(travelled.at(-1)).toBeLessThan(100);
  });
});
