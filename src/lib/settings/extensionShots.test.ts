import { describe, expect, it } from "vitest";
import { GUIDE_STEPS, shotFor } from "./extensionShots";

const browsers = ["chrome", "edge", "brave"] as const;
const languages = ["en", "es"] as const;

describe("extension guide screenshots", () => {
  const cases = browsers.flatMap((browser) =>
    GUIDE_STEPS.flatMap((step) => languages.map((language) => ({ browser, step, language }))),
  );

  it.each(cases)("has a picture for $browser $step in $language", ({ browser, step, language }) => {
    const shot = shotFor(browser, step, language);
    expect(shot?.src).toBeTruthy();
    for (const [left, top, width, height] of shot?.marks ?? []) {
      expect(left).toBeGreaterThanOrEqual(0);
      expect(top).toBeGreaterThanOrEqual(0);
      expect(left + width).toBeLessThanOrEqual(100);
      expect(top + height).toBeLessThanOrEqual(100);
    }
  });
});
