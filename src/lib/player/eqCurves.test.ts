import { describe, expect, it } from "vitest";
import { bandFrequencies, bandRange, EQ_BANDS, EQ_MAX_HZ, EQ_MIN_HZ, setBandFrequency } from "./eqCurves";

describe("eq band frequencies", () => {
  it("fills missing frequencies with the default bands", () => {
    expect(bandFrequencies()).toEqual(EQ_BANDS);
    expect(bandFrequencies([80, 160])).toEqual([80, 160, ...EQ_BANDS.slice(2)]);
  });

  it("clamps a band between its neighbours and the audible range", () => {
    const base = bandFrequencies();
    expect(setBandFrequency(base, 0, 5)[0]).toBe(EQ_MIN_HZ);
    expect(setBandFrequency(base, 0, 100)[0]).toBe(63);
    expect(setBandFrequency(base, 1, 1000)[1]).toBe(124);
    expect(setBandFrequency(base, 9, 99_999)[9]).toBe(EQ_MAX_HZ);
    expect(setBandFrequency(base, 9, 18_000)[9]).toBe(18_000);
    expect(setBandFrequency(base, 0, 32.6)[0]).toBe(33);
  });

  it("keeps moved frequencies strictly increasing", () => {
    const first = setBandFrequency(bandFrequencies(), 4, 800);
    const second = setBandFrequency(first, 5, 780);
    expect(second).toHaveLength(EQ_BANDS.length);
    for (let index = 1; index < second.length; index += 1) {
      expect(second[index]).toBeGreaterThan(second[index - 1]!);
    }
  });

  it("keeps the current band when the value is not a number", () => {
    const base = bandFrequencies();
    expect(setBandFrequency(base, 3, Number.NaN)[3]).toBe(base[3]);
  });

  it("reports the limits around each band", () => {
    const bands = bandFrequencies([20, 40, 80, 160, 320, 640, 1280, 2560, 5120, 10240]);
    expect(bandRange(bands, 0)).toEqual({ min: 20, max: 39 });
    expect(bandRange(bands, 5)).toEqual({ min: 321, max: 1279 });
    expect(bandRange(bands, 9)).toEqual({ min: 5121, max: 20_000 });
  });
});
