import type { Palette } from "@shared/contract";
import { listen } from "@/lib/ipc/client";

export const palette = $state<Palette>({
  primary: "#8a8f98",
  secondary: "#2a2c31",
  accent: "#ff7ad9",
  dark: "#0b0a14",
  light: "#f2efff",
});

function applyPaletteVariables(value: Palette): void {
  const root = document.documentElement.style;
  root.setProperty("--np-primary", value.primary);
  root.setProperty("--np-secondary", value.secondary);
  root.setProperty("--np-accent", value.accent);
  root.setProperty("--np-dark", value.dark);
  root.setProperty("--np-light", value.light);
}

export function startPalette() {
  return listen("palette", (payload) => {
    Object.assign(palette, payload);
    applyPaletteVariables(payload);
  });
}
