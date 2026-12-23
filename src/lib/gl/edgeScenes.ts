import commonSource from "@shared/edge/common.glsl?raw";
import scenesSource from "@shared/edge/scenes.glsl?raw";

export type SceneLook =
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
  | "snow";

interface SceneInfo {
  fn: string;
  reach: number;
  drops?: boolean;
}

const SCENES: Record<SceneLook, SceneInfo> = {
  snake: { fn: "rimFragment()", reach: 1.28 },
  twin: { fn: "rimFragment()", reach: 1.28 },
  lava: { fn: "lavaFragment()", reach: 2.0 },
  fireflies: { fn: "firefliesFragment()", reach: 1.6 },
  ripple: { fn: "rippleFragment()", reach: 1.5, drops: true },
  breath: { fn: "breathFragment()", reach: 1.4 },
  led: { fn: "ledFragment()", reach: 1.3 },
  leaks: { fn: "leaksFragment()", reach: 4.5 },
  smoke: { fn: "smokeFragment()", reach: 4.0 },
  hearts: { fn: "floaters(SHAPE_HEART)", reach: 3.6 },
  bubbles: { fn: "floaters(SHAPE_BUBBLE)", reach: 3.6 },
  stars: { fn: "floaters(SHAPE_STAR)", reach: 3.6 },
  confetti: { fn: "floaters(SHAPE_CONFETTI)", reach: 3.6 },
  notes: { fn: "floaters(SHAPE_NOTE)", reach: 3.6 },
  petals: { fn: "floaters(SHAPE_PETAL)", reach: 3.6 },
  butterflies: { fn: "floaters(SHAPE_BUTTERFLY)", reach: 3.6 },
  snow: { fn: "floaters(SHAPE_SNOW)", reach: 5.0 },
  fire: { fn: "fireFragment()", reach: 4.0 },
  lightning: { fn: "lightningFragment()", reach: 2.0, drops: true },
  fireworks: { fn: "fireworksFragment()", reach: 4.5, drops: true },
  rain: { fn: "rainFragment()", reach: 2.2 },
};

export const SCENE_LOOKS = Object.keys(SCENES) as SceneLook[];

export const edgeCommon = `uniform vec2 uResolution;
uniform float uTime;
uniform float uIntensity;
uniform float uThickness;
uniform float uGlow;
uniform float uPlace;
uniform float uScale;
uniform vec3 uColorA;
uniform vec3 uColorB;
uniform float uDrift;
uniform float uBeat;
uniform float uPulse;
uniform float uSwell;
uniform float uHeadA;
uniform float uHeadB;
uniform float uSpan;
uniform float uTaper;
uniform float uWiggle;
uniform float uLook;
uniform float uBand;
uniform float uSparkle;
uniform vec4 uDrops;
uniform vec4 uDropAt;
uniform float uStill;

vec2 size;
float thick;
float band;
vec4 drops;
vec4 dropAt;

float saturate(float x) {
  return clamp(x, 0.0, 1.0);
}

${commonSource}`;

const library = `#version 300 es
precision highp float;
precision highp int;
out vec4 outColor;
${edgeCommon}
${scenesSource}`;

export function isSceneLook(style: string): style is SceneLook {
  return style in SCENES;
}

export function sceneReach(look: SceneLook): number {
  return SCENES[look].reach;
}

export function sceneDrops(look: SceneLook): boolean {
  return SCENES[look].drops ?? false;
}

export function sceneFragment(look: SceneLook): string {
  return `${library}
void main() {
  size = uResolution / uScale;
  thick = uThickness / uScale;
  band = uBand;
  drops = uDrops;
  dropAt = uDropAt;
  vec4 color = ${SCENES[look].fn};
  float presence = pow(clamp(uIntensity, 0.0, 1.0), 1.6);
  outColor = vec4(color.rgb * presence, color.a * presence);
}
`;
}
