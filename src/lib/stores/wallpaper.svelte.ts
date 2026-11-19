import type { PowerState, WallpaperMedia } from "@shared/contract";
import { listen } from "@/lib/ipc/client";

export const wallpaperState = $state<{ media: WallpaperMedia | null }>({ media: null });
export const powerState = $state<PowerState>({ onBattery: false, fullscreenApp: false });

export function startWallpaper() {
  return Promise.all([
    listen("wallpaper-media", (payload) => {
      wallpaperState.media = payload;
    }),
    listen("power", (payload) => Object.assign(powerState, payload)),
  ]);
}
