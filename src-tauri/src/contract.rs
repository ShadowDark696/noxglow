use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const BROWSER_APPS: [&str; 8] = [
    "youtube", "chrome", "edge", "opera", "brave", "firefox", "vivaldi", "browser",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceId {
    Apple,
    Spotify,
    SpotifyWeb,
    Ytmusic,
    Soundcloud,
    Amazon,
    Local,
    Auto,
}

impl SourceId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Apple => "apple",
            Self::Spotify => "spotify",
            Self::SpotifyWeb => "spotify-web",
            Self::Ytmusic => "ytmusic",
            Self::Soundcloud => "soundcloud",
            Self::Amazon => "amazon",
            Self::Local => "local",
            Self::Auto => "auto",
        }
    }

    pub fn is_browser(self) -> bool {
        matches!(
            self,
            Self::SpotifyWeb | Self::Ytmusic | Self::Soundcloud | Self::Amazon
        )
    }

    pub fn browser_confirmed(app_id: &str, ext_source: Option<Self>, title_matches: bool) -> Self {
        let base = Self::from_app_id(app_id);
        let is_browser = BROWSER_APPS
            .iter()
            .any(|name| app_id.to_ascii_lowercase().contains(name));
        if !is_browser {
            return base;
        }
        match ext_source {
            Some(source) if source != Self::Auto && title_matches => source,
            _ => Self::Auto,
        }
    }

    pub fn from_app_id(app_id: &str) -> Self {
        let lower = app_id.to_ascii_lowercase();
        if lower.contains("spotify") {
            return Self::Spotify;
        }
        if lower.contains("amazon") {
            return Self::Amazon;
        }
        if lower.contains("soundcloud") {
            return Self::Soundcloud;
        }
        if lower.contains("applemusic") || lower.contains("itunes") || lower.contains("zunemusic") {
            return Self::Apple;
        }
        if BROWSER_APPS.iter().any(|name| lower.contains(name)) {
            return Self::Auto;
        }
        Self::Auto
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub source: SourceId,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub artwork_url: Option<String>,
    pub duration_ms: u64,
    pub explicit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    #[default]
    Off,
    One,
    All,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    pub track: Option<Track>,
    pub is_playing: bool,
    pub position_ms: u64,
    pub updated_at: i64,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub volume: f64,
    #[serde(default)]
    pub liked: bool,
    #[serde(default)]
    pub track_gain: f32,
}

impl Default for NowPlaying {
    fn default() -> Self {
        Self {
            track: None,
            is_playing: false,
            position_ms: 0,
            updated_at: 0,
            shuffle: false,
            repeat: RepeatMode::Off,
            volume: 0.7,
            liked: false,
            track_gain: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Palette {
    pub primary: String,
    pub secondary: String,
    pub accent: String,
    pub dark: String,
    pub light: String,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            primary: "#7c5cff".into(),
            secondary: "#2a1d4d".into(),
            accent: "#c9b8ff".into(),
            dark: "#0a0714".into(),
            light: "#f4f1ff".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BeatFrame {
    pub energy: f32,
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
    pub onset: bool,
    pub bpm: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackAnalysis {
    pub bpm: Option<f32>,
    pub energy: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverPalette {
    pub colors: Vec<String>,
    pub accent: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricSyllable {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricWord {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub syllables: Option<Vec<LyricSyllable>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<Vec<LyricWord>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<Vec<LyricWord>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lyrics {
    pub synced: bool,
    pub lines: Vec<LyricLine>,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing_doubtful: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlbumKind {
    Album,
    Single,
    Ep,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub kind: AlbumKind,
    pub artwork_url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artist {
    pub id: String,
    pub name: String,
    pub image_url: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub top: Vec<Track>,
    pub artists: Vec<Artist>,
    pub albums: Vec<Album>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub tracks: Vec<Track>,
    pub cover_url: Option<String>,
    #[serde(default)]
    pub read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SmartRules {
    pub genre: Option<String>,
    pub year_min: Option<i64>,
    pub year_max: Option<i64>,
    pub duration_min_ms: Option<u64>,
    pub duration_max_ms: Option<u64>,
    pub plays_min: Option<i64>,
    pub plays_max: Option<i64>,
    pub never_played: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartList {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub rules: SmartRules,
    #[serde(default)]
    pub count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum PlayerDesign {
    #[default]
    Albums,
    AlbumsDark,
    Arc,
    Pearl,
    Dial,
    Studio,
    Spotlight,
    Vision,
    Tile,
    Showcase,
    Pocket,
    Stage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum EdgeColorMode {
    #[default]
    Artwork,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum EdgeMotion {
    Flow,
    Still,
    #[default]
    Music,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum EdgeStyle {
    #[default]
    Neon,
    Aura,
    Line,
    Pulse,
    Comet,
    Equalizer,
    Rainbow,
    Corners,
    DoubleNeon,
    Snake,
    Twin,
    Lava,
    Fireflies,
    Ripple,
    Breath,
    Led,
    Leaks,
    Smoke,
    Fire,
    Rain,
    Lightning,
    Fireworks,
    Hearts,
    Bubbles,
    Stars,
    Confetti,
    Notes,
    Petals,
    Butterflies,
    Snow,
    Ticker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum EffectPreset {
    #[default]
    Original,
    BassBoost,
    Treble,
    Vocal,
    Acoustic,
    Electronic,
    HipHop,
    Pop,
    Rock,
    LateNight,
    Nightcore,
    Slowed,
    EightD,
    NextRoom,
    WideStereo,
    Echo,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectsSettings {
    pub preset: EffectPreset,
    pub gains: Vec<f64>,
    #[serde(default)]
    pub frequencies: Vec<f64>,
    #[serde(default)]
    pub normalize: bool,
    #[serde(default)]
    pub limiter: LimiterSettings,
}

impl Default for EffectsSettings {
    fn default() -> Self {
        Self {
            preset: EffectPreset::Original,
            gains: vec![0.0; 10],
            frequencies: Vec::new(),
            normalize: false,
            limiter: LimiterSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LimiterSettings {
    pub enabled: bool,
    pub ceiling: f64,
}

impl Default for LimiterSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            ceiling: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ListSide {
    #[default]
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlaylistSettings {
    pub enabled: bool,
    pub side: ListSide,
    pub tilt: f64,
    pub size: f64,
    pub rows: u8,
}

impl Default for PlaylistSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            side: ListSide::Left,
            tilt: 1.0,
            size: 0.4,
            rows: 8,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TrayShape {
    #[default]
    Rounded,
    Circle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TraySettings {
    pub artwork_icon: bool,
    pub shape: TrayShape,
    pub ring: bool,
    pub ring_thickness: f64,
    pub ring_glow: f64,
    pub ring_pulse: bool,
}

impl Default for TraySettings {
    fn default() -> Self {
        Self {
            artwork_icon: true,
            shape: TrayShape::Rounded,
            ring: true,
            ring_thickness: 0.5,
            ring_glow: 0.6,
            ring_pulse: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub track: Track,
    pub played_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageUsage {
    pub database: u64,
    pub artwork: u64,
    pub lyrics: u64,
    pub logs: u64,
    pub clips: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryChange {
    pub tracks: usize,
    #[serde(default)]
    pub added: Vec<Track>,
    #[serde(default)]
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalFolder {
    pub path: String,
    pub tracks: usize,
    pub available: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalFolders {
    pub folders: Vec<LocalFolder>,
    pub loose: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalFolderAdded {
    pub path: String,
    pub tracks: usize,
    pub added: usize,
    pub known: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayFailure {
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HistoryRange {
    Week,
    Month,
    All,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackCount {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub listens: u32,
    pub minutes: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceCount {
    pub source: String,
    pub listens: u32,
    pub minutes: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryStats {
    pub listens: u32,
    pub minutes: f64,
    pub top_tracks: Vec<TrackCount>,
    pub top_artists: Vec<TrackCount>,
    pub top_sources: Vec<SourceCount>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Conflict {
    pub here: String,
    pub there: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LyricSyncStage {
    Download,
    Confirm,
    Listen,
    Transcribe,
    Align,
    Done,
    Error,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricSyncStatus {
    pub stage: LyricSyncStage,
    pub percent: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConflictChoice {
    Here,
    There,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum EdgePlace {
    #[default]
    All,
    Bottom,
    Top,
    Corners,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum WallpaperFallback {
    ArtworkBlur,
    Aurora,
    #[default]
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeSettings {
    pub enabled: bool,
    pub per_monitor: HashMap<String, bool>,
    pub thickness: f64,
    pub glow: f64,
    pub speed: f64,
    pub color_mode: EdgeColorMode,
    pub custom_colors: Vec<String>,
    #[serde(default)]
    pub style: EdgeStyle,
    #[serde(default)]
    pub place: EdgePlace,
    #[serde(default)]
    pub motion: EdgeMotion,
    pub sensitivity: f64,
    pub reaction: f64,
    pub smoothness: f64,
    pub tail_length: f64,
    pub particles: f64,
    pub two_colors: bool,
    #[serde(default)]
    pub only_on_desktop: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClockSettings {
    pub enabled: bool,
    pub format24h: bool,
    pub font: String,
    pub size: f64,
    pub stretch: f64,
    pub weight: f64,
    pub tint: f64,
    pub use_artwork_color: bool,
    pub show_date: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSettings {
    pub enabled: bool,
    pub design: PlayerDesign,
    pub position: Point,
    #[serde(default = "enabled")]
    pub new_tab: bool,
    pub size: f64,
    pub tilt: f64,
    pub side_cards: u8,
    pub glass_brightness: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperSettings {
    pub enabled: bool,
    pub use_music_video: bool,
    pub fallback: WallpaperFallback,
    #[serde(default)]
    pub custom_video: Option<String>,
    #[serde(default = "half")]
    pub darkness: f64,
    #[serde(default = "first_home")]
    pub home: String,
    #[serde(default = "enabled")]
    pub yield_to_wallpaper_engine: bool,
}

fn first_home() -> String {
    "ember".into()
}

fn half() -> f64 {
    0.5
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsSettings {
    pub enabled: bool,
    pub look: String,
    pub size: f64,
    pub translate: Option<String>,
    #[serde(default = "lyric_providers")]
    pub providers: Vec<String>,
    #[serde(default = "auto_font")]
    pub font: String,
}

fn auto_font() -> String {
    "auto".into()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct DisplaySettings {
    pub main: Option<String>,
}

pub const LYRIC_PROVIDERS: [&str; 9] = [
    "glowverse",
    "betterlyrics",
    "spicy",
    "lrclib",
    "netease",
    "kugou",
    "qq",
    "kuwo",
    "genius",
];

fn lyric_providers() -> Vec<String> {
    LYRIC_PROVIDERS
        .iter()
        .map(|name| (*name).to_string())
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlassSettings {
    pub enabled: bool,
    pub distortion: f64,
    pub chromatic: bool,
    pub blur: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlaybackSettings {
    pub crossfade_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum MemorySaver {
    Off,
    #[default]
    Balanced,
    Max,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum VisualQuality {
    Full,
    #[default]
    Balanced,
    Light,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceSettings {
    pub battery_saver: bool,
    pub hide_on_fullscreen: bool,
    pub fps_cap: u16,
    #[serde(default = "enabled")]
    pub single_video: bool,
    #[serde(default)]
    pub edge_half_res: bool,
    #[serde(default = "enabled")]
    pub lazy_tray: bool,
    #[serde(default = "enabled")]
    pub still_in_low_power: bool,
    #[serde(default = "enabled")]
    pub rest_when_away: bool,
    #[serde(default)]
    pub rest_after_minutes: u32,
    #[serde(default)]
    pub memory_saver: MemorySaver,
    #[serde(default)]
    pub visual_quality: VisualQuality,
}

fn enabled() -> bool {
    true
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranslationSettings {
    #[serde(default)]
    pub endpoint: String,
    #[serde(default)]
    pub api_key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationSettings {
    pub lastfm: bool,
    pub listenbrainz: bool,
    pub discord: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutSettings {
    pub play_pause: String,
    pub next: String,
    pub previous: String,
    pub toggle_lyrics: String,
}

impl Default for ShortcutSettings {
    fn default() -> Self {
        Self {
            play_pause: "MediaPlayPause".into(),
            next: "MediaTrackNext".into(),
            previous: "MediaTrackPrevious".into(),
            toggle_lyrics: "Control+Alt+L".into(),
        }
    }
}

pub const SETTINGS_VERSION: u32 = 2;

pub fn settings_version() -> u32 {
    SETTINGS_VERSION
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "settings_version")]
    pub version: u32,
    pub edge: EdgeSettings,
    pub clock: ClockSettings,
    pub player: PlayerSettings,
    pub wallpaper: WallpaperSettings,
    pub lyrics: LyricsSettings,
    pub glass: GlassSettings,
    pub performance: PerformanceSettings,
    pub source: SourceId,
    pub integrations: IntegrationSettings,
    #[serde(default)]
    pub effects: EffectsSettings,
    #[serde(default)]
    pub shortcuts: ShortcutSettings,
    #[serde(default)]
    pub translation: TranslationSettings,
    #[serde(default)]
    pub tray: TraySettings,
    #[serde(default)]
    pub playlist: PlaylistSettings,
    #[serde(default)]
    pub display: DisplaySettings,
    #[serde(default)]
    pub playback: PlaybackSettings,
    #[serde(default)]
    pub guests: GuestSettings,
    #[serde(default)]
    pub updates: UpdateSettings,
    #[serde(default)]
    pub tv_host: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            edge: EdgeSettings {
                enabled: true,
                per_monitor: HashMap::new(),
                thickness: 24.0,
                glow: 0.8,
                speed: 1.0,
                color_mode: EdgeColorMode::Artwork,
                custom_colors: vec!["#7c5cff".into(), "#40e0d0".into()],
                style: EdgeStyle::Neon,
                place: EdgePlace::All,
                motion: EdgeMotion::Music,
                sensitivity: 0.5,
                reaction: 0.6,
                smoothness: 0.5,
                tail_length: 1.0,
                particles: 0.4,
                two_colors: true,
                only_on_desktop: false,
            },
            clock: ClockSettings {
                enabled: true,
                format24h: true,
                font: "bebas".into(),
                size: 0.5,
                stretch: 0.55,
                weight: 0.3,
                tint: 0.45,
                use_artwork_color: true,
                show_date: true,
            },
            player: PlayerSettings {
                enabled: true,
                design: PlayerDesign::Albums,
                position: Point::default(),
                new_tab: true,
                size: 0.45,
                tilt: 0.5,
                side_cards: 2,
                glass_brightness: 0.6,
            },
            wallpaper: WallpaperSettings {
                enabled: true,
                use_music_video: true,
                fallback: WallpaperFallback::System,
                custom_video: None,
                darkness: 0.5,
                home: first_home(),
                yield_to_wallpaper_engine: true,
            },
            lyrics: LyricsSettings {
                enabled: true,
                look: "liquid".into(),
                size: 1.0,
                translate: None,
                providers: lyric_providers(),
                font: auto_font(),
            },
            glass: GlassSettings {
                enabled: true,
                distortion: 1.0,
                chromatic: true,
                blur: 2.0,
            },
            performance: PerformanceSettings {
                battery_saver: false,
                hide_on_fullscreen: true,
                fps_cap: 60,
                single_video: true,
                edge_half_res: false,
                lazy_tray: true,
                still_in_low_power: true,
                rest_when_away: true,
                rest_after_minutes: 0,
                memory_saver: MemorySaver::Balanced,
                visual_quality: VisualQuality::Balanced,
            },
            source: SourceId::Auto,
            integrations: IntegrationSettings {
                lastfm: false,
                listenbrainz: false,
                discord: false,
            },
            effects: EffectsSettings::default(),
            shortcuts: ShortcutSettings::default(),
            translation: TranslationSettings::default(),
            tray: TraySettings::default(),
            playlist: PlaylistSettings::default(),
            display: DisplaySettings::default(),
            playback: PlaybackSettings::default(),
            guests: GuestSettings::default(),
            updates: UpdateSettings::default(),
            tv_host: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WallpaperKind {
    Video,
    Image,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperMedia {
    pub kind: WallpaperKind,
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PowerState {
    pub on_battery: bool,
    pub fullscreen_app: bool,
    pub energy_saver: bool,
    pub away: bool,
    pub desktop_front: bool,
    pub wallpaper_engine: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BridgeBrowser {
    Chrome,
    Edge,
    Brave,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeSetup {
    pub path: String,
    pub opened: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub id: String,
    pub name: String,
    pub primary: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StickerSpot {
    Player,
    Clock,
    Playlist,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sticker {
    pub id: String,
    pub file: String,
    pub aspect: f32,
    pub spot: StickerSpot,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub angle: f32,
}

impl Sticker {
    pub fn placed(spot: StickerSpot, id: String, file: String, aspect: f32) -> Self {
        let (x, y, size) = match spot {
            StickerSpot::Player => (0.83, 0.78, 0.11),
            StickerSpot::Clock => (0.5, 0.5, 0.3),
            StickerSpot::Playlist => (0.5, 0.5, 0.3),
        };
        Self {
            id,
            file,
            aspect,
            spot,
            x,
            y,
            size,
            angle: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistPage {
    pub name: String,
    pub bio: Option<String>,
    pub image_url: Option<String>,
    pub top_songs: Vec<Track>,
    pub albums: Vec<Album>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionSetup {
    pub connected: bool,
    pub copied: bool,
    pub version: Option<String>,
    pub browser: Option<String>,
    pub page: Option<String>,
    pub folder: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteInfo {
    pub url: String,
    pub qr: String,
    pub online: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TvDevice {
    pub name: String,
    pub host: String,
    pub has_debugging: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TvCastStatus {
    Playing,
    NeedsApproval,
    NoAdb,
    Unreachable,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum GuestMode {
    #[default]
    Queue,
    Approve,
    Control,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GuestSettings {
    pub mode: GuestMode,
    pub per_guest_limit: u8,
}

impl Default for GuestSettings {
    fn default() -> Self {
        Self {
            mode: GuestMode::Queue,
            per_guest_limit: 5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UpdateSettings {
    pub automatic: bool,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self { automatic: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuestRequest {
    pub id: String,
    pub track: Track,
    pub from: String,
    pub at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GuestLinkState {
    Off,
    Starting,
    Online,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuestLink {
    pub state: GuestLinkState,
    pub url: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationsReady {
    pub lastfm: bool,
    pub listenbrainz: bool,
    pub discord: bool,
    pub lastfm_user: String,
    pub listenbrainz_user: String,
    pub discord_app_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub available: bool,
    pub notes: Option<String>,
    pub url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_session_is_not_youtube_music_without_extension() {
        assert_eq!(SourceId::from_app_id("chrome.exe"), SourceId::Auto);
        assert_eq!(SourceId::from_app_id("msedgewebview2.exe"), SourceId::Auto);
    }

    #[test]
    fn browser_confirmed_needs_same_title() {
        assert_eq!(
            SourceId::browser_confirmed("chrome.exe", Some(SourceId::Soundcloud), true),
            SourceId::Soundcloud
        );
        assert_eq!(
            SourceId::browser_confirmed("chrome.exe", Some(SourceId::Soundcloud), false),
            SourceId::Auto
        );
        assert_eq!(
            SourceId::browser_confirmed("chrome.exe", None, true),
            SourceId::Auto
        );
    }

    #[test]
    fn non_browser_app_keeps_its_source() {
        assert_eq!(SourceId::from_app_id("Spotify.exe"), SourceId::Spotify);
        assert_eq!(
            SourceId::browser_confirmed("Spotify.exe", Some(SourceId::Ytmusic), true),
            SourceId::Spotify
        );
    }

    #[test]
    fn led_edge_style_serializes_as_led() {
        let value = serde_json::to_value(EdgeStyle::Led).expect("edge style should serialize");
        assert_eq!(value, serde_json::json!("led"));
        let parsed: EdgeStyle = serde_json::from_value(value).expect("led should deserialize");
        assert_eq!(parsed, EdgeStyle::Led);
    }
}
