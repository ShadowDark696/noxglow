import type { WallpaperMedia } from "@shared/contract";
import { listen } from "@/lib/ipc/client";
import { settingsState } from "./settings.svelte";

export const wallpaperState = $state<{ media: WallpaperMedia | null; isSwitching: boolean }>({
  media: null,
  isSwitching: false,
});

let staleUrl: string | null = null;

export function startWallpaper() {
  return listen("wallpaper-media", (payload) => {
    if (payload && payload.url === staleUrl) return;
    staleUrl = null;
    wallpaperState.isSwitching = false;
    wallpaperState.media = payload;
  });
}

export function leaveClip(): void {
  const media = wallpaperState.media;
  if (media?.kind !== "video" || settingsState.current?.wallpaper.customVideo) return;
  staleUrl = media.url;
  wallpaperState.media = null;
  wallpaperState.isSwitching = true;
}
