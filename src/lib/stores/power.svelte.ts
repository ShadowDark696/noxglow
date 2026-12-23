import type { PowerState } from "@shared/contract";
import { listen } from "@/lib/ipc/client";

export const powerState = $state<PowerState>({
  onBattery: false,
  fullscreenApp: false,
  energySaver: false,
  away: false,
  desktopFront: true,
  wallpaperEngine: false,
});

export function startPower() {
  return listen("power", (payload) => Object.assign(powerState, payload));
}
