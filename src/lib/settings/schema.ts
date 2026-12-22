import type { Settings } from "@shared/contract";
import { isSceneLook } from "@/lib/gl/edgeScenes";
import type { Key } from "@/lib/i18n/index.svelte";
import { filmLooks } from "@/lib/lyrics/film/registry";
import { allLooks } from "@/lib/lyrics/looks/catalog";
import type { Unit } from "./fieldValue";

export type SectionId =
  | "light"
  | "player"
  | "lyrics"
  | "wallpaper"
  | "desktop"
  | "glass"
  | "sources"
  | "playlists"
  | "integrations"
  | "remote"
  | "performance"
  | "general";

interface BaseField {
  group: keyof Settings;
  key: string;
  label: Key;
  title?: string;
  hint?: string;
  heading?: string;
  when?: (settings: Settings) => boolean;
}

export type Field =
  | (BaseField & { kind: "toggle" })
  | (BaseField & { kind: "slider"; min: number; max: number; step: number; unit?: Unit })
  | (BaseField & { kind: "select"; options: { value: string; label: string }[] })
  | (BaseField & { kind: "colors" | "meter" | "cache" | "display" });

export interface Section {
  id: SectionId;
  label: Key;
  block: number;
  blurb: string;
  gate?: "edge" | "player" | "lyrics" | "wallpaper" | "glass";
  fields: Field[];
}

const designs = [
  "albums",
  "albums-dark",
  "arc",
  "pearl",
  "dial",
  "studio",
  "spotlight",
  "vision",
  "tile",
  "showcase",
  "pocket",
  "stage",
];

export const LYRIC_FONTS = [
  { value: "auto", label: "Same as the look" },
  { value: "Inter", label: "Inter" },
  { value: "Montserrat", label: "Montserrat" },
  { value: "Oswald", label: "Oswald" },
  { value: "Anton", label: "Anton" },
  { value: "Bebas Neue", label: "Bebas Neue" },
  { value: "Lexend", label: "Lexend" },
  { value: "Fredoka", label: "Fredoka" },
  { value: "Playfair Display", label: "Playfair" },
  { value: "DM Serif Display", label: "DM Serif" },
  { value: "Caveat", label: "Caveat" },
  { value: "Permanent Marker", label: "Marker" },
  { value: "Staatliches", label: "Staatliches" },
  { value: "Orbitron", label: "Orbitron" },
  { value: "VT323", label: "VT323" },
];

const followsMusic = (settings: Settings): boolean =>
  isSceneLook(settings.edge.style) && settings.edge.motion === "music";

const moves = (settings: Settings): boolean =>
  isSceneLook(settings.edge.style) && settings.edge.motion !== "still";

export const sections: Section[] = [
  {
    id: "light",
    label: "light",
    block: 0,
    blurb: "The glow around your screen. The edge of this window shows it live.",
    gate: "edge",
    fields: [
      {
        kind: "toggle",
        group: "edge",
        key: "enabled",
        label: "edgeLight",
      },
      {
        kind: "select",
        group: "edge",
        key: "style",
        label: "edgeStyle",
        options: [
          { value: "neon", label: "Neon" },
          { value: "aura", label: "Aura" },
          { value: "line", label: "Line" },
          { value: "pulse", label: "Pulse" },
          { value: "comet", label: "Comet" },
          { value: "equalizer", label: "Equalizer" },
          { value: "rainbow", label: "Rainbow" },
          { value: "corners", label: "Corners" },
          { value: "double-neon", label: "Double neon" },
          { value: "snake", label: "Snake" },
          { value: "twin", label: "Twin" },
          { value: "lava", label: "Lava" },
          { value: "fireflies", label: "Fireflies" },
          { value: "ripple", label: "Ripple" },
          { value: "breath", label: "Breath" },
          { value: "led", label: "LED strip" },
          { value: "leaks", label: "Light leaks" },
          { value: "smoke", label: "Smoke" },
          { value: "fire", label: "Fire" },
          { value: "rain", label: "Rain" },
          { value: "lightning", label: "Lightning" },
          { value: "fireworks", label: "Fireworks" },
          { value: "hearts", label: "Hearts" },
          { value: "bubbles", label: "Bubbles" },
          { value: "stars", label: "Stars" },
          { value: "confetti", label: "Confetti" },
          { value: "notes", label: "Notes" },
          { value: "petals", label: "Petals" },
          { value: "butterflies", label: "Butterflies" },
          { value: "snow", label: "Snow" },
          { value: "ticker", label: "Lyrics ticker" },
        ],
      },
      {
        kind: "select",
        group: "edge",
        key: "colorMode",
        label: "edgeColorMode",
        heading: "Color",
        options: [
          { value: "artwork", label: "From the cover" },
          { value: "custom", label: "My colors" },
        ],
      },
      {
        kind: "select",
        group: "edge",
        key: "twoColors",
        label: "twoColors",
        options: [
          { value: "false", label: "One" },
          { value: "true", label: "Two that blend" },
        ],
      },
      {
        kind: "colors",
        group: "edge",
        key: "customColors",
        label: "edgeColors",
        when: (settings) => settings.edge.colorMode === "custom",
      },
      {
        kind: "select",
        group: "edge",
        key: "place",
        label: "edgePlace",
        heading: "Shape",
        options: [
          { value: "all", label: "All around" },
          { value: "bottom", label: "Bottom" },
          { value: "top", label: "Top" },
          { value: "corners", label: "Corners" },
        ],
      },
      {
        kind: "slider",
        group: "edge",
        key: "thickness",
        label: "thickness",
        min: 4,
        max: 80,
        step: 1,
        unit: "px",
        hint: "Also sets how big the LEDs, particles and flames are.",
      },
      {
        kind: "slider",
        group: "edge",
        key: "glow",
        label: "glow",
        min: 0,
        max: 1.5,
        step: 0.05,
        hint: "How far it spreads into the screen.",
      },
      {
        kind: "select",
        group: "edge",
        key: "motion",
        label: "edgeMotion",
        heading: "Movement",
        when: (settings) => isSceneLook(settings.edge.style),
        options: [
          { value: "music", label: "With the music" },
          { value: "flow", label: "On its own" },
          { value: "still", label: "Still" },
        ],
      },
      {
        kind: "slider",
        group: "edge",
        key: "speed",
        label: "speed",
        min: 0.2,
        max: 3,
        step: 0.1,
        unit: "times",
      },
      {
        kind: "meter",
        group: "edge",
        key: "meter",
        label: "musicMeter",
        when: followsMusic,
      },
      {
        kind: "slider",
        group: "edge",
        key: "sensitivity",
        label: "sensitivity",
        min: 0,
        max: 1,
        step: 0.05,
        hint: "Higher also catches the quiet beats.",
        when: followsMusic,
      },
      {
        kind: "slider",
        group: "edge",
        key: "reaction",
        label: "reaction",
        min: 0,
        max: 1,
        step: 0.05,
        hint: "How hard the light jumps on each beat.",
        when: followsMusic,
      },
      {
        kind: "slider",
        group: "edge",
        key: "smoothness",
        label: "smoothness",
        min: 0,
        max: 1,
        step: 0.05,
        hint: "How gently it settles afterwards.",
        when: followsMusic,
      },
      {
        kind: "slider",
        group: "edge",
        key: "tailLength",
        label: "tailLength",
        min: 0,
        max: 1,
        step: 0.05,
        when: moves,
      },
      {
        kind: "slider",
        group: "edge",
        key: "particles",
        label: "particles",
        min: 0,
        max: 1,
        step: 0.05,
        hint: "How many sparks it sheds.",
        when: moves,
      },
      {
        kind: "toggle",
        group: "edge",
        key: "onlyOnDesktop",
        label: "onlyOnDesktop",
        heading: "When it shows",
        hint: "Goes out while another app is in front.",
      },
    ],
  },
  {
    id: "player",
    label: "player",
    block: 0,
    blurb: "The controls and covers on your desktop.",
    gate: "player",
    fields: [
      {
        kind: "toggle",
        group: "player",
        key: "enabled",
        label: "showPlayer",
      },
      {
        kind: "select",
        group: "player",
        key: "design",
        label: "design",
        options: designs.map((value) => ({
          value,
          label: value.replace("-", " ").replace(/^./, (letter) => letter.toUpperCase()),
        })),
      },
      {
        kind: "slider",
        group: "player",
        key: "size",
        label: "playerSize",
        min: 0,
        max: 1,
        step: 0.05,
      },
      {
        kind: "select",
        group: "player",
        key: "sideCards",
        label: "sideCards",
        options: [
          { value: "1", label: "1" },
          { value: "2", label: "2" },
          { value: "3", label: "3" },
        ],
      },
      {
        kind: "slider",
        group: "player",
        key: "tilt",
        label: "playerTilt",
        min: 0,
        max: 1,
        step: 0.05,
        hint: "How far the side albums turn toward the middle.",
      },
      {
        kind: "slider",
        group: "player",
        key: "glassBrightness",
        label: "glassBrightness",
        min: 0,
        max: 1,
        step: 0.05,
      },
    ],
  },
  {
    id: "lyrics",
    label: "lyrics",
    block: 0,
    blurb: "The words, sung on your desktop.",
    gate: "lyrics",
    fields: [
      {
        kind: "toggle",
        group: "lyrics",
        key: "enabled",
        label: "lyrics",
        title: "Show lyrics",
      },
      {
        kind: "select",
        group: "lyrics",
        key: "look",
        label: "look",
        hint: "Auto picks one per song from its cover, its tempo and how fast the words go.",
        options: [...allLooks, ...filmLooks].map((look) => ({ value: look.id, label: look.name })),
      },
      {
        kind: "select",
        group: "lyrics",
        key: "font",
        label: "lyricFont",
        options: LYRIC_FONTS,
      },
      {
        kind: "slider",
        group: "lyrics",
        key: "size",
        label: "size",
        min: 0.6,
        max: 1.8,
        step: 0.05,
        hint: "Long lines shrink on their own so they never get cut.",
      },
      {
        kind: "select",
        group: "lyrics",
        key: "translate",
        label: "translate",
        hint: "Adds a translated line under each line.",
        options: [
          { value: "", label: "Off" },
          { value: "es", label: "Español" },
          { value: "en", label: "English" },
          { value: "pt", label: "Português" },
          { value: "fr", label: "Français" },
          { value: "de", label: "Deutsch" },
          { value: "it", label: "Italiano" },
          { value: "ja", label: "日本語" },
          { value: "ko", label: "한국어" },
          { value: "zh", label: "中文" },
          { value: "ru", label: "Русский" },
          { value: "ar", label: "العربية" },
          { value: "hi", label: "हिन्दी" },
          { value: "tr", label: "Türkçe" },
        ],
      },
    ],
  },
  {
    id: "wallpaper",
    label: "wallpaper",
    block: 0,
    blurb: "What plays behind your icons.",
    gate: "wallpaper",
    fields: [
      {
        kind: "toggle",
        group: "wallpaper",
        key: "enabled",
        label: "wallpaper",
        title: "Wallpaper that follows the music",
      },
      {
        kind: "toggle",
        group: "wallpaper",
        key: "useMusicVideo",
        label: "useMusicVideo",
        hint: "Plays the song's official video when there is one.",
      },
      {
        kind: "select",
        group: "wallpaper",
        key: "fallback",
        label: "fallback",
        options: [
          { value: "artwork-blur", label: "Blurred cover" },
          { value: "aurora", label: "Aurora" },
          { value: "system", label: "My wallpaper" },
        ],
      },
      {
        kind: "slider",
        group: "wallpaper",
        key: "darkness",
        label: "wallpaperDim",
        min: 0,
        max: 1,
        step: 0.05,
        hint: "Darker makes the player and the lyrics stand out.",
      },
      {
        kind: "select",
        group: "wallpaper",
        key: "customVideo",
        label: "myVideos",
        hint: "Pick one of yours and it loops instead of the song video.",
        options: [],
      },
      {
        kind: "cache",
        group: "wallpaper",
        key: "cache",
        label: "clipCache",
        hint: "Kept so they start at once next time. 500 MB at most.",
      },
    ],
  },
  {
    id: "desktop",
    label: "desktop",
    block: 0,
    blurb: "The clock, the song list and the rest of what sits on your desktop.",
    fields: [
      {
        kind: "display",
        group: "display",
        key: "main",
        label: "mainDisplay",
        hint: "Where the player, the clock and the wallpaper go.",
      },
      {
        kind: "toggle",
        group: "clock",
        key: "enabled",
        label: "spotClock",
        title: "Show the clock",
        heading: "Clock",
      },
      {
        kind: "toggle",
        group: "clock",
        key: "format24h",
        label: "format24h",
        when: (settings) => settings.clock.enabled,
      },
      {
        kind: "toggle",
        group: "clock",
        key: "showDate",
        label: "showDate",
        when: (settings) => settings.clock.enabled,
      },
      {
        kind: "slider",
        group: "clock",
        key: "size",
        label: "clockSize",
        min: 0,
        max: 1,
        step: 0.05,
        when: (settings) => settings.clock.enabled,
      },
      {
        kind: "slider",
        group: "clock",
        key: "stretch",
        label: "clockStretch",
        min: 0,
        max: 1,
        step: 0.05,
        when: (settings) => settings.clock.enabled,
      },
      {
        kind: "slider",
        group: "clock",
        key: "weight",
        label: "clockWeight",
        min: 0,
        max: 1,
        step: 0.05,
        when: (settings) => settings.clock.enabled,
      },
      {
        kind: "toggle",
        group: "clock",
        key: "useArtworkColor",
        label: "clockArtworkColor",
        when: (settings) => settings.clock.enabled,
      },
      {
        kind: "slider",
        group: "clock",
        key: "tint",
        label: "clockTint",
        min: 0,
        max: 1,
        step: 0.05,
        hint: "How much color the glass digits take.",
        when: (settings) => settings.clock.enabled,
      },
      {
        kind: "toggle",
        group: "playlist",
        key: "enabled",
        label: "desktopPlaylist",
        heading: "Song list",
        hint: "What comes next, beside the player. Only in the Albums design.",
      },
      {
        kind: "select",
        group: "playlist",
        key: "side",
        label: "listSide",
        when: (settings) => settings.playlist.enabled,
        options: [
          { value: "left", label: "Left" },
          { value: "right", label: "Right" },
        ],
      },
      {
        kind: "slider",
        group: "playlist",
        key: "rows",
        label: "listRows",
        min: 4,
        max: 12,
        step: 2,
        unit: "count",
        when: (settings) => settings.playlist.enabled,
      },
      {
        kind: "slider",
        group: "playlist",
        key: "size",
        label: "listSize",
        min: 0,
        max: 1,
        step: 0.05,
        when: (settings) => settings.playlist.enabled,
      },
      {
        kind: "slider",
        group: "playlist",
        key: "tilt",
        label: "listTilt",
        min: 0,
        max: 1,
        step: 0.05,
        when: (settings) => settings.playlist.enabled,
      },
      {
        kind: "toggle",
        group: "tray",
        key: "artworkIcon",
        label: "trayArtwork",
        heading: "Tray icon",
        hint: "The Noxglow icon, next to the Windows clock.",
      },
      {
        kind: "select",
        group: "tray",
        key: "shape",
        label: "trayShape",
        when: (settings) => settings.tray.artworkIcon,
        options: [
          { value: "rounded", label: "Rounded" },
          { value: "circle", label: "Circle" },
        ],
      },
      {
        kind: "toggle",
        group: "tray",
        key: "ring",
        label: "trayRing",
        when: (settings) => settings.tray.artworkIcon,
      },
      {
        kind: "slider",
        group: "tray",
        key: "ringThickness",
        label: "ringThickness",
        min: 0,
        max: 1,
        step: 0.05,
        when: (settings) => settings.tray.artworkIcon && settings.tray.ring,
      },
      {
        kind: "slider",
        group: "tray",
        key: "ringGlow",
        label: "ringGlow",
        min: 0,
        max: 1,
        step: 0.05,
        when: (settings) => settings.tray.artworkIcon && settings.tray.ring,
      },
      {
        kind: "toggle",
        group: "tray",
        key: "ringPulse",
        label: "ringPulse",
        when: (settings) => settings.tray.artworkIcon && settings.tray.ring,
      },
    ],
  },
  {
    id: "glass",
    label: "glass",
    block: 0,
    blurb: "How the panels bend what is behind them.",
    gate: "glass",
    fields: [
      {
        kind: "toggle",
        group: "glass",
        key: "enabled",
        label: "glass",
        title: "Liquid glass",
        hint: "Off uses flat dark panels and saves GPU.",
      },
      {
        kind: "slider",
        group: "glass",
        key: "distortion",
        label: "distortion",
        min: 0,
        max: 1.5,
        step: 0.05,
      },
      {
        kind: "slider",
        group: "glass",
        key: "blur",
        label: "blur",
        hint: "More makes the text easier to read over a busy video.",
        min: 0,
        max: 8,
        step: 0.5,
        unit: "px",
      },
      {
        kind: "toggle",
        group: "glass",
        key: "chromatic",
        label: "chromatic",
        hint: "Splits the light into colors at the edges.",
      },
    ],
  },
  {
    id: "sources",
    label: "sources",
    block: 1,
    blurb: "Where the songs come from and how they play.",
    fields: [
      {
        kind: "toggle",
        group: "player",
        key: "newTab",
        label: "newTab",
        hint: "Songs you pick here open in a tab of their own, so your playlist stays where it was. Off, they replace what is playing.",
      },
      {
        kind: "slider",
        group: "playback",
        key: "crossfadeMs",
        label: "crossfade",
        hint: "Only between songs from your own folders.",
        min: 0,
        max: 12000,
        step: 500,
        unit: "seconds",
      },
    ],
  },
  {
    id: "playlists",
    label: "playlists",
    block: 1,
    blurb: "Yours, the ones you bring in and the ones that fill themselves.",
    fields: [],
  },
  {
    id: "integrations",
    label: "integrations",
    block: 1,
    blurb: "Tell other apps what you are listening to.",
    fields: [],
  },
  {
    id: "remote",
    label: "remote",
    block: 1,
    blurb: "From your phone, your friends or the TV.",
    fields: [],
  },
  {
    id: "performance",
    label: "performance",
    block: 2,
    blurb: "For laptops, old GPUs and full screen games.",
    fields: [
      {
        kind: "select",
        group: "performance",
        key: "visualQuality",
        label: "visualQuality",
        hint: "Balanced stops the endless loops. Light also drops transitions, blur and distortion.",
        options: [
          { value: "full", label: "Full" },
          { value: "balanced", label: "Balanced" },
          { value: "light", label: "Light" },
        ],
      },
      {
        kind: "select",
        group: "performance",
        key: "fpsCap",
        label: "fpsCap",
        options: ["30", "60", "120"].map((value) => ({ value, label: value })),
      },
      {
        kind: "select",
        group: "performance",
        key: "memorySaver",
        label: "memorySaver",
        hint: "After a minute of silence. Moderate closes the wallpaper and the light. Maximum also hides the player.",
        options: [
          { value: "off", label: "Off" },
          { value: "balanced", label: "Moderate" },
          { value: "max", label: "Maximum" },
        ],
      },
      {
        kind: "toggle",
        group: "performance",
        key: "hideOnFullscreen",
        label: "hideOnFullscreen",
        heading: "When it steps aside",
        hint: "Pauses everything while a game or a movie fills the screen.",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "restWhenAway",
        label: "restWhenAway",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "batterySaver",
        label: "batterySaver",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "stillInLowPower",
        label: "stillInLowPower",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "edgeHalfRes",
        label: "edgeHalfRes",
        heading: "Fine tuning",
        hint: "Looks almost the same and uses less GPU.",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "singleVideo",
        label: "singleVideo",
        hint: "The player and the wallpaper share it instead of each loading its own.",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "lazyTray",
        label: "lazyTray",
        hint: "Saves memory. The menu takes a moment the first time.",
      },
    ],
  },
  {
    id: "general",
    label: "general",
    block: 2,
    blurb: "Language, startup, shortcuts and updates.",
    fields: [],
  },
];

export function isAwake(section: Section, settings: Settings): boolean {
  return !section.gate || settings[section.gate].enabled;
}

export function visibleFields(section: Section, settings: Settings): Field[] {
  const awake = isAwake(section, settings);
  return section.fields.filter(
    (field) => (awake || field.key === "enabled") && (!field.when || field.when(settings)),
  );
}
