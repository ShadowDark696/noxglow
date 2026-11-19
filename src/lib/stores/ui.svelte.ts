export type PanelName =
  "none" | "lyrics" | "queue" | "equalizer" | "search" | "playlists" | "sleep" | "source" | "volume";

export const ui = $state<{ panel: PanelName }>({ panel: "none" });

export function togglePanel(name: PanelName): void {
  ui.panel = ui.panel === name ? "none" : name;
}

export function closePanel(): void {
  ui.panel = "none";
}
