import { describe, expect, it } from "vitest";
import { formatBytes, totalBytes } from "./storageFormat";

describe("storage format", () => {
  it("shows bytes, kilobytes, megabytes and gigabytes", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1500)).toBe("2 KB");
    expect(formatBytes(7_500_000)).toBe("7.5 MB");
    expect(formatBytes(1_260_000_000)).toBe("1.3 GB");
  });

  it("treats bad or negative values as empty", () => {
    expect(formatBytes(-4)).toBe("0 B");
    expect(formatBytes(Number.NaN)).toBe("0 B");
  });

  it("adds every storage area into the total", () => {
    expect(totalBytes({ database: 10, artwork: 20, lyrics: 30, logs: 40, clips: 50 })).toBe(150);
  });
});
