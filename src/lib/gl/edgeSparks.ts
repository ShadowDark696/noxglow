import { Geometry, type OGLRenderingContext } from "ogl";
import { edgeCommon } from "./edgeScenes";

const EMBER_SPACING = 34;

export const sparkVertex = /* glsl */ `#version 300 es
precision highp float;
precision highp int;
in vec2 position;
in float mote;
out vec2 vLocal;
out float vStretch;
out vec3 vColor;
${edgeCommon}

float roll(float generation, uint lane) {
  return hash(vec2(mote, generation), lane);
}

void hide() {
  vLocal = vec2(0.0);
  vStretch = 1.0;
  vColor = vec3(0.0);
  gl_Position = vec4(2.0, 2.0, 0.0, 1.0);
}

void main() {
  size = uResolution / uScale;
  float bend = min(size.x, size.y) * 0.2;
  float total = 2.0 * (size.x + size.y - 4.0 * bend) + 2.0 * PI * bend;
  float cycle = 1.9 + roll(-1.0, 11u) * 1.4;
  float clock = uTime + roll(-2.0, 12u) * cycle;
  float generation = floor(clock / cycle);
  float age = clock - generation * cycle;
  float life = cycle * (0.55 + 0.3 * roll(generation, 1u));
  if (age > life) {
    hide();
    return;
  }
  float chance = roll(generation, 2u);
  float allowed = sstep(chance - 0.08, chance + 0.08, uSparkle);
  if (allowed <= 0.0) {
    hide();
    return;
  }
  float glide = (roll(generation, 4u) - 0.5) * 18.0 * age + (roll(generation, 3u) - 0.5) * 60.0;
  float along = fract(mote * 0.6180339887 + glide / total);
  vec2 lit = litBy(along);
  float lightness = lit.x + lit.y;
  if (lightness <= 0.001) {
    hide();
    return;
  }
  float reach = 22.0 + roll(generation, 5u) * 40.0;
  float ease = 2.2 + roll(generation, 6u) * 1.6;
  float settle = exp(-ease * age);
  float depth = 3.0 + reach * (1.0 - settle);
  float rate = reach * ease * settle;
  float u = age / life;
  float envelope = sstep(0.0, 0.1, u) * pow(1.0 - u, 0.8);
  float flicker = 0.7 + 0.3 * sin(age * (7.0 + 6.0 * roll(generation, 7u)) + roll(generation, 8u) * 2.0 * PI);
  float inside = 1.0 - sstep(uBand * 0.65, uBand, depth);
  vec3 tint = (uColorA * lit.x + uColorB * lit.y) / lightness;
  vec3 hot = mix(tint, vec3(1.0), 0.45 * (1.0 - u));
  vec2 centre = rimPoint(along, depth, size, bend);
  vec2 ahead = rimPoint(along, depth + 1.0, size, bend) - centre;
  vec2 inward = dot(ahead, ahead) > 0.0 ? normalize(ahead) : vec2(0.0, 1.0);
  vec2 across = vec2(-inward.y, inward.x);
  float presence = pow(saturate(uIntensity), 1.5);
  vColor = hot * envelope * flicker * allowed * inside * saturate(lightness * 1.4) * presence * uPulse
    * placeMask(centre);
  vStretch = 1.0 + min(rate / 25.0, 2.5);
  float radius = 0.9 + roll(generation, 9u);
  vLocal = position * vec2(5.0 * vStretch, 5.0);
  vec2 spot = (centre + (inward * vLocal.x + across * vLocal.y) * radius) / size;
  gl_Position = vec4(spot.x * 2.0 - 1.0, 1.0 - spot.y * 2.0, 0.0, 1.0);
}
`;

export const sparkFragment = /* glsl */ `#version 300 es
precision highp float;
in vec2 vLocal;
in float vStretch;
in vec3 vColor;
out vec4 outColor;

void main() {
  vec2 q = vec2(vLocal.x / vStretch, vLocal.y);
  float d2 = dot(q, q);
  float glow = exp(-d2) + 0.3 * exp(-d2 / 8.0);
  vec3 light = vColor * glow;
  outColor = vec4(light, max(light.r, max(light.g, light.b)));
}
`;

export function sparkSlots(width: number, height: number): number {
  const bend = Math.min(width, height) * 0.2;
  const total = 2 * (width + height - 4 * bend) + 2 * Math.PI * bend;
  return Math.max(Math.floor(total / EMBER_SPACING), 4);
}

export function sparkGeometry(gl: OGLRenderingContext, slots: number): Geometry {
  return new Geometry(gl, {
    position: { size: 2, data: new Float32Array([-1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, 1]) },
    mote: { size: 1, instanced: 1, data: Float32Array.from({ length: slots }, (_, index) => index) },
  });
}
