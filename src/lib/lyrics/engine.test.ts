import { describe, expect, it } from "vitest";
import { estimateWords, findActiveLineIndex, lineProgress } from "./engine";

const lines = [
  { startMs: 0, endMs: 1000, text: "one" },
  { startMs: 1000, endMs: 2000, text: "two words" },
  { startMs: 3000, endMs: 4000, text: "three" },
];

describe("lyrics engine", () => {
  it("finds the active line", () => {
    expect(findActiveLineIndex(lines, -5)).toBe(-1);
    expect(findActiveLineIndex(lines, 0)).toBe(0);
    expect(findActiveLineIndex(lines, 1500)).toBe(1);
    expect(findActiveLineIndex(lines, 2500)).toBe(1);
    expect(findActiveLineIndex(lines, 9000)).toBe(2);
  });

  it("clamps line progress", () => {
    const line = lines[1]!;
    expect(lineProgress(line, 0)).toBe(0);
    expect(lineProgress(line, 1500)).toBeCloseTo(0.5);
    expect(lineProgress(line, 5000)).toBe(1);
  });

  it("splits a line into timed words", () => {
    const words = estimateWords(lines[1]!);
    expect(words).toHaveLength(2);
    expect(words[0]!.startMs).toBe(1000);
    expect(words[1]!.endMs).toBeCloseTo(2000);
  });
});
