import { createCoverArt, createDarkWallpaper } from "./mockArt";
import type { Album, Lyrics, NowPlaying, Palette, PlayerDesign, Settings, Track } from "@shared/contract";

const trackSeeds: [string, string, string][] = [
  ["Afterglow Drive", "Lumen Arc", "Neon Tides"],
  ["Violet Hour", "Lumen Arc", "Neon Tides"],
  ["Static Bloom", "Paper Satellites", "Low Orbit"],
  ["Midnight Frame", "Paper Satellites", "Low Orbit"],
  ["Glasswork", "Noct", "Refraction"],
  ["Copper Rain", "Noct", "Refraction"],
  ["Slow Burn", "Lumen Arc", "Afterimage"],
  ["Paper Moon", "Paper Satellites", "Deep Field"],
  ["Heat Haze", "Noct", "Deep Field"],
];

export const mockTracks: Track[] = trackSeeds.map(([title, artist, album], index) => ({
  id: `mock-${index}`,
  source: "auto",
  title,
  artist,
  album,
  artworkUrl: createCoverArt(index),
  durationMs: 180000 + index * 12000,
  explicit: false,
}));

export const mockPalette: Palette = {
  primary: "#b4643c",
  secondary: "#e8751a",
  accent: "#ff9a3c",
  dark: "#0b0a10",
  light: "#f6efe8",
};

export const mockAlbums: Album[] = [
  "Neon Tides",
  "Low Orbit",
  "Refraction",
  "Afterimage",
  "Deep Field",
  "Heat Haze",
  "Copper Rain",
].map((title, index) => ({
  id: `album-${index}`,
  title,
  year: 2019 + index,
  kind: "album",
  artworkUrl: createCoverArt(index + 3),
}));

export const mockLyrics: Lyrics = {
  synced: true,
  source: "mock",
  lines: [
    { text: "Lights come up across the water", agent: "v1" },
    { text: "Every edge begins to hum (hum along)", agent: "v1" },
    { text: "Hold the color, let it carry", agent: "v2" },
    { text: "Till the morning overcomes", agent: "v1" },
    { text: "We were always meant to glow", agent: "v2" },
    { text: "Louder than the quiet below", agent: "v1" },
  ].map((line, index) => {
    const startMs = index * 5000 + (index > 3 ? 6000 : 0);
    return { ...line, startMs, endMs: startMs + (index === 3 ? 2500 : 4800) };
  }),
};

function requestedDesign(): PlayerDesign {
  const requested = new URLSearchParams(location.search).get("design");
  const designs: PlayerDesign[] = [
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
  return designs.find((design) => design === requested) ?? "albums";
}

export const mockSettings: Settings = {
  edge: {
    enabled: true,
    perMonitor: {},
    thickness: 34,
    glow: 1,
    speed: 1,
    colorMode: "artwork",
    style: "neon",
    place: "all",
    customColors: [],
    motion: "music",
    sensitivity: 0.5,
    reaction: 0.6,
    smoothness: 0.5,
    tailLength: 1,
    particles: 0.4,
    twoColors: true,
    onlyOnDesktop: false,
  },
  clock: {
    enabled: true,
    format24h: true,
    font: "Bebas Neue",
    size: 0.5,
    stretch: 0.55,
    weight: 0.3,
    tint: 0.45,
    useArtworkColor: true,
    showDate: true,
  },
  player: {
    enabled: true,
    design: requestedDesign(),
    position: { x: 0.5, y: 0.7 },
    newTab: true,
    size: 0.45,
    tilt: 0.5,
    sideCards: 2,
    glassBrightness: 0.6,
  },
  wallpaper: {
    enabled: new URLSearchParams(location.search).get("wall") !== "off",
    useMusicVideo: true,
    fallback: "aurora",
    customVideo: null,
    darkness: 0.5,
    home: new URLSearchParams(location.search).get("home") ?? "ember",
    yieldToWallpaperEngine: true,
  },
  lyrics: {
    enabled: true,
    look: new URLSearchParams(location.search).get("look") ?? "liquid",
    size: 1,
    translate: null,
    providers: ["glowverse", "betterlyrics", "spicy", "lrclib", "netease", "kugou", "qq", "kuwo", "genius"],
    font: "auto",
  },
  glass: { enabled: true, distortion: 1, chromatic: true, blur: 2 },
  performance: {
    batterySaver: false,
    hideOnFullscreen: true,
    fpsCap: 60,
    singleVideo: true,
    edgeHalfRes: false,
    lazyTray: true,
    stillInLowPower: true,
    restWhenAway: true,
    restAfterMinutes: 0,
    memorySaver: "balanced",
    visualQuality: "balanced",
  },
  source: "auto",
  integrations: { lastfm: false, listenbrainz: false, discord: false },
  effects: {
    preset: "original",
    gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    frequencies: [],
    normalize: false,
    limiter: { enabled: true, ceiling: 1 },
  },
  playlist: { enabled: true, side: "left", tilt: 1, size: 0.4, rows: 8 },
  display: { main: null },
  playback: { crossfadeMs: 3000 },
  updates: { automatic: true },
  tray: {
    artworkIcon: true,
    shape: "rounded",
    ring: true,
    ringThickness: 0.5,
    ringGlow: 0.6,
    ringPulse: true,
  },
};

export const mockWallpaperUrl = createDarkWallpaper();

export function initialNowPlaying(): NowPlaying {
  return {
    track: mockTracks[0] ?? null,
    isPlaying: true,
    positionMs: 0,
    updatedAt: Date.now(),
    shuffle: false,
    repeat: "off",
    volume: 0.7,
    trackGain: -2.4,
    liked: false,
  };
}
