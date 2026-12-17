import type { Lyrics } from "@shared/contract";
import { listen } from "@/lib/ipc/client";
import { toggleLyricsOnly } from "./ui.svelte";

export const lyricsState = $state<{ current: Lyrics | null; loading: boolean }>({
  current: null,
  loading: false,
});

export function startLyrics() {
  return Promise.all([
    listen("lyrics", (payload) => {
      lyricsState.current = payload;
      lyricsState.loading = false;
    }),
    listen("toggle-lyrics", () => toggleLyricsOnly()),
  ]);
}
