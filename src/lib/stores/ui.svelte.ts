export type PanelName =
  | "none"
  | "lyrics"
  | "queue"
  | "equalizer"
  | "search"
  | "playlists"
  | "sleep"
  | "source"
  | "volume"
  | "more"
  | "settings";

export const ui = $state<{ panel: PanelName; isCompact: boolean }>({ panel: "none", isCompact: false });

export function togglePanel(name: PanelName): void {
  ui.panel = ui.panel === name ? "none" : name;
}

export function closePanel(): void {
  ui.panel = "none";
}

export function toggleCompact(): void {
  ui.isCompact = !ui.isCompact;
}
