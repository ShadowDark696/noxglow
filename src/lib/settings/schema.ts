import type { Settings } from "@shared/contract";
import type { Key } from "@/lib/i18n/index.svelte";
import { allLooks } from "@/lib/lyrics/looks/catalog";
import { filmLooks } from "@/lib/lyrics/film/registry";

export type SectionId =
  | "light"
  | "player"
  | "lyrics"
  | "wallpaper"
  | "glass"
  | "performance"
  | "integrations"
  | "playlists"
  | "remote"
  | "extras";

interface BaseField {
  group: keyof Settings;
  key: string;
  label: Key;
  title?: string;
  hint?: string;
  heading?: string;
}

export type Field =
  | (BaseField & { kind: "toggle" })
  | (BaseField & { kind: "slider"; min: number; max: number; step: number })
  | (BaseField & { kind: "select"; options: { value: string; label: string }[] });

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

export const sections: { id: SectionId; label: Key; icon: string; blurb: string; fields: Field[] }[] = [
  {
    id: "light",
    label: "light",
    icon: "spark",
    blurb: "Glow around your screen that moves with the music.",
    fields: [
      {
        kind: "toggle",
        group: "edge",
        key: "enabled",
        label: "enabled",
        title: "Edge light",
        hint: "A light that hugs the edges of your screen.",
      },
      {
        kind: "select",
        group: "edge",
        key: "style",
        label: "edgeStyle",
        hint: "The look of the light. The preview above shows it live with a test beat, or with your music when something plays.",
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
        key: "place",
        label: "edgePlace",
        hint: "Which part of the screen glows.",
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
        hint: "How wide the light is. Also sets the size of LEDs, particles and flames.",
      },
      {
        kind: "slider",
        group: "edge",
        key: "glow",
        label: "glow",
        min: 0,
        max: 1.5,
        step: 0.05,
        hint: "How far the soft glow spreads into the screen.",
      },
      {
        kind: "slider",
        group: "edge",
        key: "speed",
        label: "speed",
        min: 0.2,
        max: 3,
        step: 0.1,
        hint: "How fast the light moves. The beat still drives the pulses.",
      },
      {
        kind: "toggle",
        group: "clock",
        key: "enabled",
        label: "enabled",
        title: "Clock",
        heading: "On the desktop",
        hint: "Big clock on the desktop.",
      },
      {
        kind: "toggle",
        group: "clock",
        key: "format24h",
        label: "format24h",
        hint: "Show 17:30 instead of 5:30.",
      },
    ],
  },
  {
    id: "player",
    label: "player",
    icon: "player",
    blurb: "The floating player and its layout.",
    fields: [
      {
        kind: "toggle",
        group: "player",
        key: "enabled",
        label: "enabled",
        hint: "Show the player on the desktop. Turn it off to keep only the light, clock and wallpaper.",
      },
      {
        kind: "select",
        group: "player",
        key: "design",
        label: "design",
        hint: "Each design arranges the covers, the song and the controls differently. Settings stay open while it switches.",
        options: designs.map((value) => ({
          value,
          label: value.replace("-", " ").replace(/^./, (letter) => letter.toUpperCase()),
        })),
      },
      {
        kind: "toggle",
        group: "player",
        key: "newTab",
        label: "newTab",
        hint: "On: the first song you pick in Noxglow opens one extra browser tab and pauses the tab that was playing, so your playlist stays; every later pick reuses that same tab. Off: it replaces the song in the tab that is already playing.",
      },
    ],
  },
  {
    id: "lyrics",
    label: "lyrics",
    icon: "lyrics",
    blurb: "How the karaoke lyrics look and read.",
    fields: [
      {
        kind: "toggle",
        group: "lyrics",
        key: "enabled",
        label: "enabled",
        hint: "Show synced lyrics on the desktop when the song has them.",
      },
      {
        kind: "select",
        group: "lyrics",
        key: "look",
        label: "look",
        hint: "How each line appears. Auto picks one per song from its cover colors, tempo and how fast the words go.",
        options: [...allLooks, ...filmLooks].map((look) => ({ value: look.id, label: look.name })),
      },
      {
        kind: "slider",
        group: "lyrics",
        key: "size",
        label: "size",
        min: 0.6,
        max: 1.8,
        step: 0.05,
        hint: "Text size. Long lines shrink on their own so they never get cut.",
      },
      {
        kind: "select",
        group: "lyrics",
        key: "translate",
        label: "translate",
        hint: "Adds a translated line under each lyric line.",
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
    icon: "image",
    blurb: "What plays behind everything.",
    fields: [
      {
        kind: "toggle",
        group: "wallpaper",
        key: "enabled",
        label: "enabled",
        hint: "Noxglow draws behind your desktop icons while music plays.",
      },
      {
        kind: "toggle",
        group: "wallpaper",
        key: "useMusicVideo",
        label: "useMusicVideo",
        hint: "Play the song's official video behind your desktop.",
      },
      {
        kind: "select",
        group: "wallpaper",
        key: "fallback",
        label: "fallback",
        hint: "What shows when the song has no video: the cover blurred, a moving aurora or your normal wallpaper.",
        options: [
          { value: "artwork-blur", label: "Blurred cover" },
          { value: "aurora", label: "Aurora" },
          { value: "system", label: "My wallpaper" },
        ],
      },
      {
        kind: "select",
        group: "wallpaper",
        key: "customVideo",
        label: "myVideos",
        hint: "Song video uses each song clip. Add video loads an MP4, WebM or MOV of yours and loops it behind everything.",
        options: [],
      },
    ],
  },
  {
    id: "glass",
    label: "glass",
    icon: "glass",
    blurb: "How the liquid glass bends the light.",
    fields: [
      {
        kind: "toggle",
        group: "glass",
        key: "enabled",
        label: "enabled",
        hint: "Real refracting glass on panels. Off uses flat dark panels and saves GPU.",
      },
      {
        kind: "slider",
        group: "glass",
        key: "distortion",
        label: "distortion",
        hint: "How much the glass bends what is behind it.",
        min: 0,
        max: 1.5,
        step: 0.05,
      },
      {
        kind: "toggle",
        group: "glass",
        key: "chromatic",
        label: "chromatic",
        hint: "Rainbow fringes on the glass edges.",
      },
      {
        kind: "slider",
        group: "glass",
        key: "blur",
        label: "blur",
        hint: "Frosting of the glass. Higher reads better on busy videos.",
        min: 0,
        max: 8,
        step: 0.5,
      },
    ],
  },
  {
    id: "performance",
    label: "performance",
    icon: "gauge",
    blurb: "Keep it smooth on laptops and battery.",
    fields: [
      {
        kind: "toggle",
        group: "performance",
        key: "batterySaver",
        label: "batterySaver",
        hint: "Lighter effects when unplugged.",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "hideOnFullscreen",
        label: "hideOnFullscreen",
        hint: "Pause everything while a game or video is fullscreen.",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "singleVideo",
        label: "singleVideo",
        hint: "Decode the music video once and share it, instead of once per screen.",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "edgeHalfRes",
        label: "edgeHalfRes",
        hint: "Draw the edge light at half resolution. Looks almost the same, uses less GPU.",
      },
      {
        kind: "toggle",
        group: "performance",
        key: "lazyTray",
        label: "lazyTray",
        hint: "Only animate the tray icon while its menu is open.",
      },
      {
        kind: "select",
        group: "performance",
        key: "fpsCap",
        label: "fpsCap",
        hint: "Highest frame rate for the animations.",
        options: ["30", "60", "120"].map((value) => ({ value, label: value })),
      },
    ],
  },
  {
    id: "integrations",
    label: "integrations",
    icon: "plug",
    blurb: "Send what you listen to to other apps and profiles.",
    fields: [],
  },
  {
    id: "playlists",
    label: "playlists",
    icon: "queue",
    blurb: "Your saved and imported playlists.",
    fields: [],
  },
  { id: "remote", label: "remote", icon: "remote", blurb: "Control Noxglow from your phone.", fields: [] },
  {
    id: "extras",
    label: "extras",
    icon: "grid",
    blurb: "Local music, stickers, extension and updates.",
    fields: [],
  },
];
