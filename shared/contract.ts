export type SourceId =
  "apple" | "spotify" | "spotify-web" | "ytmusic" | "soundcloud" | "amazon" | "local" | "auto";

export interface Track {
  id: string;
  source: SourceId;
  title: string;
  artist: string;
  album: string;
  artworkUrl: string | null;
  durationMs: number;
  explicit: boolean;
}

export type RepeatMode = "off" | "one" | "all";

export interface NowPlaying {
  track: Track | null;
  isPlaying: boolean;
  positionMs: number;
  updatedAt: number;
  shuffle: boolean;
  repeat: RepeatMode;
  volume: number;
  trackGain: number;
  liked: boolean;
}

export interface Palette {
  primary: string;
  secondary: string;
  accent: string;
  dark: string;
  light: string;
}

export interface TrackAnalysis {
  bpm: number | null;
  energy: number[];
}

export interface CoverPalette {
  colors: string[];
  accent: string;
}

export interface BeatFrame {
  energy: number;
  bass: number;
  mid: number;
  high: number;
  onset: boolean;
  bpm: number | null;
}

export interface LyricSyllable {
  startMs: number;
  endMs: number;
  text: string;
}

export interface LyricWord {
  startMs: number;
  endMs: number;
  text: string;
  syllables?: LyricSyllable[];
}

export interface LyricLine {
  startMs: number;
  endMs: number;
  text: string;
  words?: LyricWord[];
  agent?: string;
  background?: LyricWord[];
}

export interface Lyrics {
  synced: boolean;
  lines: LyricLine[];
  source: string;
  timingDoubtful?: boolean;
}

export type AlbumKind = "album" | "single" | "ep";

export interface Album {
  id: string;
  title: string;
  year: number | null;
  kind: AlbumKind;
  artworkUrl: string;
}

export interface Artist {
  id: string;
  name: string;
  imageUrl: string;
}

export interface SearchResult {
  top: Track[];
  artists: Artist[];
  albums: Album[];
}

export interface Playlist {
  id: string;
  name: string;
  tracks: Track[];
  coverUrl: string | null;
  readOnly?: boolean;
}

export interface SmartRules {
  genre?: string | null;
  yearMin?: number | null;
  yearMax?: number | null;
  durationMinMs?: number | null;
  durationMaxMs?: number | null;
  playsMin?: number | null;
  playsMax?: number | null;
  neverPlayed?: boolean;
}

export interface SmartList {
  id: string;
  name: string;
  rules: SmartRules;
  count?: number;
}

export type PlayerDesign =
  | "albums"
  | "albums-dark"
  | "arc"
  | "pearl"
  | "dial"
  | "studio"
  | "spotlight"
  | "vision"
  | "tile"
  | "showcase"
  | "pocket"
  | "stage";

export type EdgeColorMode = "artwork" | "custom";

export type EdgeMotion = "flow" | "still" | "music";

export type EdgeStyle =
  | "neon"
  | "aura"
  | "line"
  | "pulse"
  | "comet"
  | "equalizer"
  | "rainbow"
  | "corners"
  | "double-neon"
  | "snake"
  | "twin"
  | "lava"
  | "fireflies"
  | "ripple"
  | "breath"
  | "led"
  | "leaks"
  | "smoke"
  | "fire"
  | "rain"
  | "lightning"
  | "fireworks"
  | "hearts"
  | "bubbles"
  | "stars"
  | "confetti"
  | "notes"
  | "petals"
  | "butterflies"
  | "snow"
  | "ticker";

export type EdgePlace = "all" | "bottom" | "top" | "corners";
export type WallpaperFallback = "artwork-blur" | "aurora" | "system";

export interface EdgeSettings {
  enabled: boolean;
  perMonitor: Record<string, boolean>;
  thickness: number;
  glow: number;
  speed: number;
  colorMode: EdgeColorMode;
  style: EdgeStyle;
  place: EdgePlace;
  customColors: string[];
  motion: EdgeMotion;
  sensitivity: number;
  reaction: number;
  smoothness: number;
  tailLength: number;
  particles: number;
  twoColors: boolean;
  onlyOnDesktop: boolean;
}

export interface ClockSettings {
  enabled: boolean;
  format24h: boolean;
  font: string;
  size: number;
  stretch: number;
  weight: number;
  tint: number;
  useArtworkColor: boolean;
  showDate: boolean;
}

export interface PlayerSettings {
  enabled: boolean;
  design: PlayerDesign;
  position: { x: number; y: number };
  newTab: boolean;
  size: number;
  tilt: number;
  sideCards: 1 | 2 | 3;
  glassBrightness: number;
}

export interface WallpaperSettings {
  enabled: boolean;
  useMusicVideo: boolean;
  fallback: WallpaperFallback;
  customVideo: string | null;
  darkness: number;
  home: string;
  yieldToWallpaperEngine: boolean;
}

export interface LyricsSettings {
  enabled: boolean;
  look: string;
  size: number;
  translate: string | null;
  providers: string[];
  font: string;
}

export interface DisplaySettings {
  main: string | null;
}

export interface GlassSettings {
  enabled: boolean;
  distortion: number;
  chromatic: boolean;
  blur: number;
}

export interface PlaybackSettings {
  crossfadeMs: number;
}

export type MemorySaver = "off" | "balanced" | "max";

export type VisualQuality = "full" | "balanced" | "light";

export interface PerformanceSettings {
  batterySaver: boolean;
  hideOnFullscreen: boolean;
  fpsCap: 30 | 60 | 120;
  singleVideo: boolean;
  edgeHalfRes: boolean;
  lazyTray: boolean;
  stillInLowPower: boolean;
  restWhenAway: boolean;
  restAfterMinutes: number;
  memorySaver: MemorySaver;
  visualQuality: VisualQuality;
}

export interface IntegrationSettings {
  lastfm: boolean;
  listenbrainz: boolean;
  discord: boolean;
}

export type EffectPreset =
  | "original"
  | "bass-boost"
  | "treble"
  | "vocal"
  | "acoustic"
  | "electronic"
  | "hip-hop"
  | "pop"
  | "rock"
  | "late-night"
  | "nightcore"
  | "slowed"
  | "eight-d"
  | "next-room"
  | "wide-stereo"
  | "echo"
  | "custom";

export interface LimiterSettings {
  enabled: boolean;
  ceiling: number;
}

export interface EffectsSettings {
  preset: EffectPreset;
  gains: number[];
  frequencies?: number[];
  normalize?: boolean;
  limiter?: LimiterSettings;
}

export interface PlaylistSettings {
  enabled: boolean;
  side: "left" | "right";
  tilt: number;
  size: number;
  rows: number;
}

export type TrayShape = "rounded" | "circle";

export interface TraySettings {
  artworkIcon: boolean;
  shape: TrayShape;
  ring: boolean;
  ringThickness: number;
  ringGlow: number;
  ringPulse: boolean;
}

export interface ShortcutSettings {
  playPause: string;
  next: string;
  previous: string;
  toggleLyrics: string;
}

export interface TranslationSettings {
  endpoint: string;
  apiKey: string;
}

export interface Settings {
  version?: number;
  edge: EdgeSettings;
  clock: ClockSettings;
  player: PlayerSettings;
  wallpaper: WallpaperSettings;
  lyrics: LyricsSettings;
  glass: GlassSettings;
  performance: PerformanceSettings;
  source: SourceId;
  integrations: IntegrationSettings;
  effects: EffectsSettings;
  shortcuts?: ShortcutSettings;
  translation?: TranslationSettings;
  tray: TraySettings;
  playlist: PlaylistSettings;
  display: DisplaySettings;
  playback?: PlaybackSettings;
  guests?: GuestSettings;
  updates?: UpdateSettings;
  tvHost?: string | null;
}

export interface WallpaperMedia {
  kind: "video" | "image";
  url: string;
}

export interface PowerState {
  onBattery: boolean;
  fullscreenApp: boolean;
  energySaver: boolean;
  away: boolean;
  desktopFront: boolean;
  wallpaperEngine: boolean;
}

export type BridgeBrowser = "chrome" | "edge" | "brave";

export interface BridgeSetup {
  path: string;
  opened: boolean;
}

export interface MonitorInfo {
  id: string;
  name: string;
  primary: boolean;
}

export interface HistoryEntry {
  track: Track;
  playedAt: number;
}

export type HistoryRange = "week" | "month" | "all";

export interface TrackCount {
  id: string;
  title: string;
  artist: string;
  listens: number;
  minutes: number;
}

export interface SourceCount {
  source: string;
  listens: number;
  minutes: number;
}

export interface HistoryStats {
  listens: number;
  minutes: number;
  topTracks: TrackCount[];
  topArtists: TrackCount[];
  topSources: SourceCount[];
}

export interface Conflict {
  here: string;
  there: string;
}

export type ConflictChoice = "here" | "there" | "both";

export type LyricSyncStage = "download" | "confirm" | "listen" | "transcribe" | "align" | "done" | "error";

export interface LyricSyncStatus {
  stage: LyricSyncStage;
  percent: number;
  message?: string;
}

export type StickerSpot = "player" | "clock" | "playlist";

export interface Sticker {
  id: string;
  file: string;
  aspect: number;
  spot: StickerSpot;
  x: number;
  y: number;
  size: number;
  angle: number;
}

export interface ArtistPage {
  name: string;
  bio: string | null;
  imageUrl: string | null;
  topSongs: Track[];
  albums: Album[];
}

export interface ExtensionSetup {
  connected: boolean;
  copied: boolean;
  version: string | null;
  browser: string | null;
  page: string | null;
  folder: string | null;
}

export interface IntegrationsReady {
  lastfm: boolean;
  listenbrainz: boolean;
  discord: boolean;
  lastfmUser: string;
  listenbrainzUser: string;
  discordAppId: string;
}

export interface RemoteInfo {
  url: string;
  qr: string;
  online: boolean;
}

export interface TvDevice {
  name: string;
  host: string;
  hasDebugging: boolean;
}

export type TvCastStatus = "playing" | "needs-approval" | "no-adb" | "unreachable" | "failed";

export type GuestMode = "queue" | "approve" | "control";

export interface UpdateSettings {
  automatic: boolean;
}

export interface GuestSettings {
  mode: GuestMode;
  perGuestLimit: number;
}

export interface GuestRequest {
  id: string;
  track: Track;
  from: string;
  at: number;
}

export type GuestLinkState = "off" | "starting" | "online" | "failed";

export interface GuestLink {
  state: GuestLinkState;
  url: string | null;
  message: string | null;
}

export interface UpdateInfo {
  current: string;
  latest: string;
  available: boolean;
  notes: string | null;
  url: string | null;
}

export interface StorageUsage {
  database: number;
  artwork: number;
  lyrics: number;
  logs: number;
  clips: number;
}

export interface LibraryChange {
  tracks: number;
  added?: Track[];
  removed?: string[];
}

export interface LocalFolder {
  path: string;
  tracks: number;
  available: boolean;
}

export interface LocalFolders {
  folders: LocalFolder[];
  loose: number;
}

export interface LocalFolderAdded {
  path: string;
  tracks: number;
  added: number;
  known: boolean;
}

export interface PlayFailure {
  title: string;
  message: string;
}

export interface EventMap {
  "now-playing": NowPlaying;
  "library-changed": LibraryChange;
  "play-failed": PlayFailure;
  palette: Palette;
  beat: BeatFrame;
  kick: BeatFrame;
  lyrics: Lyrics | null;
  "artist-albums": Album[];
  "up-next": Track[];
  "wallpaper-media": WallpaperMedia | null;
  settings: Settings;
  power: PowerState;
  conflict: Conflict;
  "browser-hint": string;
  "lyric-sync": LyricSyncStatus;
  "guest-requests": GuestRequest[];
  "guest-link": GuestLink;
  "party-queue-changed": Track[];
  "toggle-lyrics": void;
}

export interface CommandMap {
  play_pause: { args: void; result: void };
  open_settings: { args: void; result: void };
  open_logs: { args: void; result: void };
  replay_events: { args: void; result: void };
  wallpaper_videos: { args: void; result: string[] };
  wallpaper_add_video: { args: void; result: string | null };
  wallpaper_remove_video: { args: { path: string }; result: void };
  wallpaper_other_clip: { args: void; result: boolean };
  wallpaper_cache_size: { args: void; result: number };
  wallpaper_cache_clear: { args: void; result: void };
  resolve_conflict: { args: { keep: ConflictChoice }; result: void };
  next: { args: void; result: void };
  previous: { args: void; result: void };
  seek: { args: { positionMs: number }; result: void };
  set_volume: { args: { volume: number }; result: void };
  set_shuffle: { args: { value: boolean }; result: void };
  set_repeat: { args: { value: RepeatMode }; result: void };
  like: { args: { track: Track }; result: boolean };
  liked_tracks: { args: void; result: Track[] };
  history_list: {
    args: { limit?: number; page?: number; filter?: string };
    result: HistoryEntry[];
  };
  history_clear: { args: { before?: number | null }; result: number };
  history_stats: { args: { range: HistoryRange }; result: HistoryStats };
  scan_library: { args: { path: string }; result: number };
  search_library: { args: { query: string }; result: Track[] };
  record_audio_start: { args: void; result: void };
  record_audio_drain: { args: void; result: number[] };
  record_audio_stop: { args: void; result: void };
  record_ffmpeg_ready: { args: void; result: boolean };
  record_save: { args: void; result: string };
  storage_usage: { args: void; result: StorageUsage };
  search: { args: { query: string; source: SourceId }; result: SearchResult };
  cover_palette: { args: { imagePath: string }; result: CoverPalette };
  analyze_track: { args: { path: string }; result: TrackAnalysis };
  play_track: { args: { track: Track }; result: void };
  play_album: { args: { albumId: string; source: SourceId }; result: void };
  queue_reorder: { args: { from: number; to: number }; result: Track[] };
  queue_remove: { args: { index: number }; result: Track[] };
  queue_add: { args: { track: Track; next: boolean }; result: Track[] };
  get_settings: { args: void; result: Settings };
  set_settings: { args: { patch: Partial<Settings> }; result: Settings };
  set_source: { args: { source: SourceId }; result: void };
  lyrics_search: { args: { query: string }; result: Lyrics[] };
  lyrics_offset_get: { args: { trackKey: string }; result: number };
  lyrics_offset_set: { args: { trackKey: string; ms: number }; result: void };
  lyrics_apply: { args: { lyrics: Lyrics }; result: void };
  lyrics_share: { args: { track: Track; lyrics: Lyrics }; result: number };
  lyrics_sync: { args: { lyrics: Lyrics }; result: Lyrics };
  lyrics_sync_ready: { args: void; result: boolean };
  lyrics_studio_ready: { args: void; result: boolean };
  lyrics_studio_install: { args: void; result: void };
  lyrics_sync_listen: { args: { accept: boolean }; result: void };
  playlists_list: { args: void; result: Playlist[] };
  playlist_save: { args: { playlist: Playlist }; result: Playlist[] };
  playlist_delete: { args: { id: string }; result: Playlist[] };
  playlist_import: { args: { url: string }; result: Playlist[] };
  import_playlist: { args: { path: string }; result: Playlist[] };
  export_playlist: {
    args: { playlistId: string; path: string; relative?: boolean };
    result: number;
  };
  playlists_web_sync: { args: void; result: Playlist[] };
  smart_lists: { args: void; result: SmartList[] };
  smart_list_save: { args: { list: SmartList }; result: SmartList[] };
  smart_list_delete: { args: { id: string }; result: SmartList[] };
  smart_list_tracks: { args: { id: string }; result: Track[] };
  local_folders: { args: void; result: LocalFolders };
  local_add_folder: { args: { path: string }; result: LocalFolderAdded };
  local_remove_folder: { args: { path: string | null }; result: LocalFolders };
  local_pick_folder: { args: void; result: LocalFolderAdded | null };
  reveal_in_folder: { args: { path: string }; result: void };
  sleep_timer: { args: { minutes: number | null }; result: void };
  monitors: { args: void; result: MonitorInfo[] };
  bridge_setup: { args: { browser: BridgeBrowser }; result: BridgeSetup };
  stickers_list: { args: void; result: Sticker[] };
  sticker_add: { args: { spot?: StickerSpot }; result: Sticker | null };
  sticker_update: { args: { sticker: Sticker }; result: Sticker[] };
  sticker_remove: { args: { id: string }; result: Sticker[] };
  stickers_clear: { args: void; result: Sticker[] };
  sticker_url: { args: { id: string }; result: string | null };
  cut_sticker: { args: { imagePath: string }; result: string };
  artist_page: { args: { name: string }; result: ArtistPage };
  extension_state: { args: void; result: ExtensionSetup };
  extension_open_folder: { args: void; result: void };
  update_check: { args: void; result: UpdateInfo };
  update_install: { args: void; result: boolean };
  check_update: { args: void; result: UpdateInfo };
  install_update: { args: void; result: boolean };
  curtain_toggle: { args: void; result: boolean };
  remote_info: { args: void; result: RemoteInfo };
  tv_scan: { args: void; result: TvDevice[] };
  tv_cast: { args: { host: string }; result: TvCastStatus };
  tv_stop: { args: { host: string }; result: void };
  guest_link_start: { args: void; result: GuestLink };
  guest_link_stop: { args: void; result: GuestLink };
  guest_link_status: { args: void; result: GuestLink };
  guest_requests: { args: void; result: GuestRequest[] };
  guest_resolve: { args: { id: string; accept: boolean }; result: GuestRequest[] };
  integrations_ready: { args: void; result: IntegrationsReady };
  integration_save: { args: { service: string; values: Record<string, string> }; result: IntegrationsReady };
  integration_forget: { args: { service: string }; result: IntegrationsReady };
  lastfm_login_start: { args: void; result: void };
  lastfm_login_finish: { args: void; result: IntegrationsReady };
  open_web: { args: { url: string }; result: void };
  lyrics_translate_ready: { args: void; result: boolean };
  translate_lyrics: { args: { lines: LyricLine[]; targetLang: string }; result: LyricLine[] };
  estimate_word_timing: { args: { lines: LyricLine[] }; result: LyricLine[] };
}

export interface AppErrorPayload {
  code:
    | "message"
    | "no-session"
    | "not-configured"
    | "unknown-source"
    | "invalid-input"
    | "network"
    | "database"
    | "io"
    | "json"
    | "tauri"
    | "image"
    | "audio";
  message: string;
}
