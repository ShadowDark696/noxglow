import { describe, expect, it } from "vitest";
import { litPath, roman } from "./phase";

describe("litPath", () => {
  it("draws nothing for a new moon", () => {
    expect(litPath(0, 50)).toBe("");
    expect(litPath(-1, 50)).toBe("");
  });

  it("closes a full disc for a full moon", () => {
    expect(litPath(1, 50)).toBe("M0 -50A50 50 0 1 1 0 50A50 50 0 1 1 0 -50Z");
  });

  it("bends the terminator right while waxing and left once past half", () => {
    expect(litPath(0.25, 40)).toContain("A20.000 40 0 0 0 0 -40Z");
    expect(litPath(0.75, 40)).toContain("A20.000 40 0 0 1 0 -40Z");
  });

  it("flattens the terminator at first quarter", () => {
    expect(litPath(0.5, 40)).toContain("A0.000 40");
  });
});

describe("roman", () => {
  it("numbers the install log", () => {
    expect([0, 1, 2, 3].map(roman)).toEqual(["I", "II", "III", "IV"]);
  });
});
