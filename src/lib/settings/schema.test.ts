import { describe, expect, it, vi } from "vitest";

vi.stubGlobal("navigator", { language: "es-CO" });
vi.stubGlobal("document", { documentElement: { lang: "" } });
vi.stubGlobal("addEventListener", () => undefined);
vi.stubGlobal("location", { search: "" });
vi.mock("@/lib/lyrics/film/registry", () => ({ filmLooks: [] }));

const { mockSettings } = await import("@/lib/ipc/mockData");
const { sections, visibleFields } = await import("./schema");
const { hasSpanish } = await import("./schemaEs");

const NAMES = new Set(["1", "2", "3", "30", "60", "120", "Aurora", "Aura", "Confetti", "Lava"]);

describe("settings schema", () => {
  it("shows only the main switch while a feature is off", () => {
    const light = sections.find((section) => section.id === "light")!;
    const off = structuredClone(mockSettings);
    off.edge.enabled = false;
    expect(visibleFields(light, off).map((field) => field.key)).toEqual(["enabled"]);
  });

  it("never lists the same setting twice", () => {
    const keys = sections.flatMap((section) => section.fields.map((field) => `${field.group}.${field.key}`));
    expect(new Set(keys).size).toBe(keys.length);
  });

  it("has every sentence in spanish", () => {
    const texts = sections.flatMap((section) => [
      section.blurb,
      ...section.fields.flatMap((field) => [
        field.title,
        field.hint,
        field.heading,
        ...(field.kind === "select" && !["look", "font", "translate", "design"].includes(field.key)
          ? field.options.map((option) => option.label)
          : []),
      ]),
    ]);
    const missing = texts.filter((text) => text && !NAMES.has(text) && !hasSpanish(text));
    expect(missing).toEqual([]);
  });
});
