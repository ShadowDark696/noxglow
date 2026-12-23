use crate::contract::EdgeStyle;

const COMMON: &str = include_str!("../../../shared/edge/common.glsl");
const SCENES: &str = include_str!("../../../shared/edge/scenes.glsl");
const CLASSIC: &str = include_str!("../../../shared/edge/classic.glsl");
const SPARKS: &str = include_str!("../../../shared/edge/sparks.glsl");

const PRELUDE: &str = "
#define vec2 float2
#define vec3 float3
#define vec4 float4
#define uvec3 uint3
#define mix lerp
#define fract frac
#define atan atan2

cbuffer Uniforms : register(b0) {
  vec4 uDrops;
  vec4 uDropAt;
  vec3 uColorA;
  float uTime;
  vec3 uColorB;
  float uIntensity;
  vec2 uResolution;
  float uThickness;
  float uGlow;
  float uPlace;
  float uScale;
  float uDrift;
  float uBeat;
  float uPulse;
  float uSwell;
  float uHeadA;
  float uHeadB;
  float uSpan;
  float uTaper;
  float uWiggle;
  float uLook;
  float uBand;
  float uSparkle;
  float uStill;
  float uStyle;
  float uBass;
  float uMid;
  float uHigh;
  float uSpare;
};

static vec2 size;
static float thick;
static float band;
static vec4 drops;
static vec4 dropAt;
static vec4 gl_FragCoord;

float mod(float x, float y) {
  return x - y * floor(x / y);
}

vec3 mod(vec3 x, float y) {
  return x - y * floor(x / y);
}

void begin(vec4 spot) {
  gl_FragCoord = vec4(spot.x, uResolution.y - spot.y, spot.z, spot.w);
  size = uResolution / uScale;
  thick = uThickness / uScale;
  band = uBand;
  drops = uDrops;
  dropAt = uDropAt;
}
";

pub const SCREEN: &str = "
float4 main(uint id : SV_VertexID) : SV_Position {
  float2 corner = float2(id == 1 ? 3.0 : -1.0, id == 2 ? -3.0 : 1.0);
  return float4(corner, 0.0, 1.0);
}
";

const EMBER: &str = "
struct Ember {
  float4 spot : SV_Position;
  float2 local : TEXCOORD0;
  float stretch : TEXCOORD1;
  float3 tone : TEXCOORD2;
};
";

const EMBER_VERTEX: &str = "
Ember main(uint id : SV_VertexID, uint mote : SV_InstanceID) {
  begin(float4(0.0, 0.0, 0.0, 1.0));
  float2 corner = float2((id & 1) ? 1.0 : -1.0, (id & 2) ? 1.0 : -1.0);
  Ember ember;
  ember.spot = emberPlace(corner, float(mote), ember.local, ember.stretch, ember.tone);
  return ember;
}
";

const EMBER_PIXEL: &str = "
float4 main(Ember ember) : SV_Target {
  return emberGlow(ember.local, ember.stretch, ember.tone);
}
";

#[derive(Clone, Copy)]
struct Scene {
    call: &'static str,
    reach: f64,
    drops: bool,
}

fn scene_of(style: EdgeStyle) -> Option<Scene> {
    let (call, reach, drops) = match style {
        EdgeStyle::Snake | EdgeStyle::Twin => ("rimFragment()", 1.28, false),
        EdgeStyle::Lava => ("lavaFragment()", 2.0, false),
        EdgeStyle::Fireflies => ("firefliesFragment()", 1.6, false),
        EdgeStyle::Ripple => ("rippleFragment()", 1.5, true),
        EdgeStyle::Breath => ("breathFragment()", 1.4, false),
        EdgeStyle::Led => ("ledFragment()", 1.3, false),
        EdgeStyle::Leaks => ("leaksFragment()", 4.5, false),
        EdgeStyle::Smoke => ("smokeFragment()", 4.0, false),
        EdgeStyle::Hearts => ("floaters(SHAPE_HEART)", 3.6, false),
        EdgeStyle::Bubbles => ("floaters(SHAPE_BUBBLE)", 3.6, false),
        EdgeStyle::Stars => ("floaters(SHAPE_STAR)", 3.6, false),
        EdgeStyle::Confetti => ("floaters(SHAPE_CONFETTI)", 3.6, false),
        EdgeStyle::Notes => ("floaters(SHAPE_NOTE)", 3.6, false),
        EdgeStyle::Petals => ("floaters(SHAPE_PETAL)", 3.6, false),
        EdgeStyle::Butterflies => ("floaters(SHAPE_BUTTERFLY)", 3.6, false),
        EdgeStyle::Snow => ("floaters(SHAPE_SNOW)", 5.0, false),
        EdgeStyle::Fire => ("fireFragment()", 4.0, false),
        EdgeStyle::Lightning => ("lightningFragment()", 2.0, true),
        EdgeStyle::Fireworks => ("fireworksFragment()", 4.5, true),
        EdgeStyle::Rain => ("rainFragment()", 2.2, false),
        EdgeStyle::Neon
        | EdgeStyle::Aura
        | EdgeStyle::Line
        | EdgeStyle::Pulse
        | EdgeStyle::Comet
        | EdgeStyle::Equalizer
        | EdgeStyle::Rainbow
        | EdgeStyle::Corners
        | EdgeStyle::DoubleNeon
        | EdgeStyle::Ticker => return None,
    };
    Some(Scene { call, reach, drops })
}

pub fn is_scene(style: EdgeStyle) -> bool {
    scene_of(style).is_some()
}

pub fn drops(style: EdgeStyle) -> bool {
    scene_of(style).is_some_and(|scene| scene.drops)
}

pub fn reach(style: EdgeStyle) -> f64 {
    if let Some(scene) = scene_of(style) {
        return scene.reach;
    }
    match style {
        EdgeStyle::Aura | EdgeStyle::Equalizer => 3.0,
        EdgeStyle::Line | EdgeStyle::Ticker => 1.0,
        EdgeStyle::Pulse => 3.4,
        EdgeStyle::DoubleNeon => 1.4,
        _ => 1.28,
    }
}

pub fn classic_index(style: EdgeStyle) -> f32 {
    match style {
        EdgeStyle::Aura => 1.0,
        EdgeStyle::Line | EdgeStyle::Ticker => 2.0,
        EdgeStyle::Pulse => 3.0,
        EdgeStyle::Comet => 4.0,
        EdgeStyle::Equalizer => 5.0,
        EdgeStyle::Rainbow => 6.0,
        EdgeStyle::Corners => 7.0,
        EdgeStyle::DoubleNeon => 8.0,
        _ => 0.0,
    }
}

pub fn call_of(style: EdgeStyle) -> &'static str {
    scene_of(style).map_or("classicFragment()", |scene| scene.call)
}

fn hlsl(glsl: &str) -> String {
    format!("\n{glsl}").replace("\nconst ", "\nstatic const ")
}

pub fn pixel(style: EdgeStyle) -> String {
    let (library, faded) = if is_scene(style) {
        (SCENES, " * pow(saturate(uIntensity), 1.6)")
    } else {
        (CLASSIC, "")
    };
    format!(
        "{PRELUDE}{}{}
float4 main(float4 spot : SV_Position) : SV_Target {{
  begin(spot);
  return {}{faded};
}}
",
        hlsl(COMMON),
        hlsl(library),
        call_of(style)
    )
}

fn ember(main: &str) -> String {
    format!("{PRELUDE}{}{}{EMBER}{main}", hlsl(COMMON), hlsl(SPARKS))
}

pub fn ember_vertex() -> String {
    ember(EMBER_VERTEX)
}

pub fn ember_pixel() -> String {
    ember(EMBER_PIXEL)
}
