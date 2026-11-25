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
  | "settings"
  | "lyric-search"
  | "history";

const LYRICS_KEY = "noxglow.lyricsOpen";

function storedBase(): PanelName {
  try {
    return localStorage.getItem(LYRICS_KEY) === "1" ? "lyrics" : "none";
  } catch {
    return "none";
  }
}

const base = storedBase();

export const ui = $state<{ panel: PanelName; base: PanelName; isCompact: boolean }>({
  panel: base,
  base,
  isCompact: false,
});

function setBase(value: PanelName): void {
  ui.base = value;
  try {
    localStorage.setItem(LYRICS_KEY, value === "lyrics" ? "1" : "0");
  } catch {
    return;
  }
}

export function togglePanel(name: PanelName): void {
  if (name === "lyrics") {
    setBase(ui.panel === "lyrics" ? "none" : "lyrics");
    ui.panel = ui.base;
    return;
  }
  ui.panel = ui.panel === name ? ui.base : name;
}

export function closePanel(): void {
  ui.panel = ui.base;
}

export function toggleCompact(): void {
  ui.isCompact = !ui.isCompact;
}
