export type GlassMode = "svg" | "webgl" | "simple";

const forcedModes: GlassMode[] = ["svg", "webgl", "simple"];

function forcedMode(): GlassMode | null {
  const requested = new URLSearchParams(location.search).get("glass");
  return forcedModes.find((mode) => mode === requested) ?? null;
}

export function detectGlassMode(isEnabled: boolean): GlassMode {
  if (!isEnabled) return "simple";
  const forced = forcedMode();
  if (forced) return forced;
  const isWindows = navigator.userAgent.includes("Windows");
  const canUseSvg = CSS.supports("backdrop-filter", "url(#probe)");
  if (isWindows && canUseSvg) return "svg";
  return "webgl";
}
