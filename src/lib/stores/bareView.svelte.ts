import { toggleLyricsOnly, ui } from "./ui.svelte";

export const bareView = $state({ isBare: false });

export function toggleOnlyView(withLyrics: boolean): void {
  bareView.isBare = !ui.isLyricsOnly && !withLyrics;
  toggleLyricsOnly();
}
