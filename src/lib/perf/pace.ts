import { powerState } from "@/lib/stores/power.svelte";
import { settingsState } from "@/lib/stores/settings.svelte";
import { frameIntervalMs } from "./frameCap";

const CALM_FPS = 30;

export function paceMs(): number {
  const performance = settingsState.current?.performance;
  const chosen = frameIntervalMs(performance?.fpsCap);
  const isSmooth = powerState.desktopFront && performance?.visualQuality === "full";
  return isSmooth ? chosen : Math.max(chosen, frameIntervalMs(CALM_FPS));
}
