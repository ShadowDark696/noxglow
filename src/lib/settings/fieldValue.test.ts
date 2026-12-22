import { describe, expect, it } from "vitest";
import { showValue } from "./fieldValue";

describe("slider values", () => {
  it("reads like a person would say it", () => {
    expect(showValue(0.55, "percent", "Off")).toBe("55%");
    expect(showValue(24, "px", "Off")).toBe("24 px");
    expect(showValue(2.5, "px", "Off")).toBe("2.5 px");
    expect(showValue(1, "times", "Off")).toBe("1.0×");
    expect(showValue(8, "count", "Off")).toBe("8");
  });

  it("shows the crossfade in seconds and zero as off", () => {
    expect(showValue(3500, "seconds", "Off")).toBe("3.5 s");
    expect(showValue(3000, "seconds", "Off")).toBe("3 s");
    expect(showValue(0, "seconds", "Off")).toBe("Off");
  });
});
