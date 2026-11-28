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
  | "history"
  | "artist";

const LYRICS_KEY = "noxglow.lyricsOpen";

function storedBase(): PanelName {
  try {
    return localStorage.getItem(LYRICS_KEY) === "1" ? "lyrics" : "none";
  } catch {
    return "none";
  }
}

const base = storedBase();

export const ui = $state<{
  panel: PanelName;
  base: PanelName;
  isCompact: boolean;
  isLyricsOnly: boolean;
  artist: string;
  settingsSection: string;
  settingsScroll: number;
}>({
  panel: base,
  base,
  isCompact: false,
  isLyricsOnly: false,
  artist: "",
  settingsSection: "light",
  settingsScroll: 0,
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

export function openArtist(name: string): void {
  ui.artist = name;
  ui.panel = "artist";
}

export function toggleCompact(): void {
  ui.isCompact = !ui.isCompact;
}

export function toggleLyricsOnly(): void {
  ui.isLyricsOnly = !ui.isLyricsOnly;
}
