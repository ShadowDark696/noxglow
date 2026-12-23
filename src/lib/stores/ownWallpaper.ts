import { powerState } from "./power.svelte";
import { settingsState } from "./settings.svelte";

export function showsOwnWallpaper(): boolean {
  const wallpaper = settingsState.current?.wallpaper;
  if (!wallpaper?.enabled) return false;
  return !(wallpaper.yieldToWallpaperEngine && powerState.wallpaperEngine);
}
