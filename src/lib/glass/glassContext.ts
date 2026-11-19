import { detectGlassMode, type GlassMode } from "./platform";
import type { WebglGlassBackdrop } from "./webglGlass";

export interface GlassContext {
  mode: GlassMode;
  distortion: number;
  chromatic: boolean;
  blur: number;
  backdrop: WebglGlassBackdrop | null;
}

export const glassContext: GlassContext = {
  mode: detectGlassMode(true),
  distortion: 1,
  chromatic: true,
  blur: 2,
  backdrop: null,
};

export function applyGlassSettings(settings: {
  enabled: boolean;
  distortion: number;
  chromatic: boolean;
  blur: number;
}): void {
  glassContext.mode = detectGlassMode(settings.enabled);
  glassContext.distortion = settings.distortion;
  glassContext.chromatic = settings.chromatic;
  glassContext.blur = settings.blur;
}
