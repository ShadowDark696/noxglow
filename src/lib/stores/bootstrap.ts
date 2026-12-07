import { invoke, type Unlisten } from "@/lib/ipc/client";
import { startBeat } from "./beat";
import { startLibrary } from "./library.svelte";
import { startLyrics } from "./lyrics.svelte";
import { startNowPlaying } from "./nowPlaying.svelte";
import { startPalette } from "./palette.svelte";
import { startPower } from "./power.svelte";
import { startProgress } from "./progress.svelte";
import { startSettings } from "./settings.svelte";
import { startViewport } from "./viewport.svelte";
import { startWallpaper } from "./wallpaper.svelte";

export type StoreName =
  | "nowPlaying"
  | "palette"
  | "beat"
  | "lyrics"
  | "library"
  | "settings"
  | "wallpaper"
  | "progress"
  | "viewport"
  | "power";

const starters: Record<StoreName, () => Promise<Unlisten | Unlisten[]> | Unlisten> = {
  nowPlaying: startNowPlaying,
  palette: startPalette,
  beat: startBeat,
  lyrics: startLyrics,
  library: async () => await startLibrary(),
  settings: startSettings,
  wallpaper: async () => await startWallpaper(),
  progress: startProgress,
  viewport: startViewport,
  power: startPower,
};

export async function startStores(names: StoreName[]): Promise<() => void> {
  const stops = await Promise.all(names.map((name) => starters[name]()));
  invoke("replay_events").catch(() => {});
  return () => stops.flat().forEach((stop) => stop());
}
