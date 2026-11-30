import type { EdgeSettings, PerformanceSettings } from "@shared/contract";

interface Power {
  desktopFront: boolean;
  energySaver: boolean;
}

export function liveEdge(
  edge: EdgeSettings,
  performance: PerformanceSettings | undefined,
  power: Power,
  isMonitorOn = true,
): EdgeSettings {
  const isAllowed = !edge.onlyOnDesktop || power.desktopFront;
  const isHeld = (performance?.stillInLowPower ?? true) && power.energySaver;
  return {
    ...edge,
    enabled: edge.enabled && isMonitorOn && isAllowed,
    motion: isHeld ? "still" : edge.motion,
  };
}
