import type { WallpaperMedia } from "@shared/contract";
import { listen } from "@/lib/ipc/client";

export const wallpaperState = $state<{ media: WallpaperMedia | null }>({ media: null });

export function startWallpaper() {
  return listen("wallpaper-media", (payload) => {
    wallpaperState.media = payload;
  });
}
