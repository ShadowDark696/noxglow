import { powerState } from "@/lib/stores/power.svelte";
import { settingsState } from "@/lib/stores/settings.svelte";
import { frameIntervalMs } from "./frameCap";

const BEHIND_FPS = 30;

export function paceMs(): number {
  const chosen = frameIntervalMs(settingsState.current?.performance.fpsCap);
  return powerState.desktopFront ? chosen : Math.max(chosen, frameIntervalMs(BEHIND_FPS));
}
