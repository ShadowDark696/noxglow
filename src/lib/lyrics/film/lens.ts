import { halo } from "./effects";
import type { FilmEffect } from "./fx";

export interface Warp {
  canvas: OffscreenCanvas;
  strength: number;
  x: number;
  y: number;
  zoom?: number;
  barrel?: number;
}

const PULL = `uniform sampler2D u_base;
uniform sampler2D u_layer;
uniform float u_power;
uniform vec2 u_center;
uniform vec2 u_ratio;
void main() {
  vec2 uv = v_uv;
  for (int i = 1; i < 16; i++) {
    uv -= u_center;
    uv *= u_ratio;
    float d = length(uv * 2.0);
    uv = uv * pow(d * d + 1.0, -u_power);
    uv /= u_ratio;
    uv += u_center;
  }
  vec4 top = texture(u_layer, uv);
  vec4 base = texture(u_base, v_uv);
  color = top + base * (1.0 - top.a);
}`;

const ZOOM = `uniform sampler2D u_base;
uniform sampler2D u_layer;
uniform float u_zoom;
uniform float u_barrel;
uniform vec2 u_center;
uniform vec2 u_ratio;
void main() {
  vec2 t = (v_uv - u_center) * u_ratio / u_zoom;
  vec2 uv = u_center + t * (1.0 + u_barrel * dot(t, t)) / u_ratio;
  vec4 top = texture(u_layer, uv);
  if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) top = vec4(0.0);
  vec4 base = texture(u_base, v_uv);
  color = top + base * (1.0 - top.a);
}`;

const LINES = `uniform sampler2D u_in;
uniform vec2 u_step;
uniform float u_gain;
uniform float u_seed;
uniform vec3 u_first;
uniform vec3 u_second;
float luma(vec2 uv) {
  vec4 c = texture(u_in, uv);
  return dot(c.rgb, vec3(0.299, 0.587, 0.114));
}
vec2 hash2(vec2 p) {
  vec2 q = vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)));
  return fract(sin(q) * 43758.5453) * 2.0 - 1.0;
}
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(mix(dot(hash2(i), f), dot(hash2(i + vec2(1.0, 0.0)), f - vec2(1.0, 0.0)), u.x), mix(dot(hash2(i + vec2(0.0, 1.0)), f - vec2(0.0, 1.0)), dot(hash2(i + vec2(1.0, 1.0)), f - vec2(1.0, 1.0)), u.x), u.y);
}
void main() {
  vec2 s = u_step;
  float x = luma(v_uv + vec2(s.x, -s.y)) + 2.0 * luma(v_uv + vec2(s.x, 0.0)) + luma(v_uv + s) - luma(v_uv - s) - 2.0 * luma(v_uv - vec2(s.x, 0.0)) - luma(v_uv + vec2(-s.x, s.y));
  float y = luma(v_uv + vec2(-s.x, s.y)) + 2.0 * luma(v_uv + vec2(0.0, s.y)) + luma(v_uv + s) - luma(v_uv - s) - 2.0 * luma(v_uv - vec2(0.0, s.y)) - luma(v_uv + vec2(s.x, -s.y));
  float edge = smoothstep(0.1, 0.57, (x * x + y * y) * u_gain);
  vec2 at = gl_FragCoord.xy / max(u_size.x, u_size.y) * 9.0;
  float field = noise(at + vec2(u_seed * 0.3, -u_seed * 0.2)) + 0.5 * noise(at * 2.1 - u_seed * 0.25);
  float web = 1.0 - smoothstep(0.03, 0.07, abs(field));
  vec3 light = (web * u_first + (1.0 - web) * u_second) * edge * edge;
  float a = max(max(light.r, light.g), light.b);
  color = vec4(light, a);
}`;

const ADD = `uniform sampler2D u_in;
uniform sampler2D u_light;
void main() {
  vec4 a = texture(u_in, v_uv);
  vec4 b = texture(u_light, v_uv);
  color = vec4(min(a.rgb + b.rgb * (1.0 - a.a * 0.92), vec3(1.0)), max(a.a, b.a));
}`;

const LIME = [185 / 255, 1, 57 / 255];
const SKY = [109 / 255, 151 / 255, 1];

export function warped(source: () => Warp[]): FilmEffect {
  return (kit, input) => {
    const longest = Math.max(kit.width, kit.height);
    const ratio = [kit.width / longest, kit.height / longest];
    let layer = input;
    source().forEach((warp, at) => {
      const top = kit.upload(`warp-${at}`, warp.canvas);
      if (warp.zoom !== undefined) {
        layer = kit.pass(
          ZOOM,
          { u_base: layer, u_layer: top },
          { u_zoom: warp.zoom, u_barrel: warp.barrel ?? 0, u_center: [warp.x, warp.y], u_ratio: ratio },
        );
        return;
      }
      layer = kit.pass(
        PULL,
        { u_base: layer, u_layer: top },
        { u_power: Math.pow(warp.strength * 0.0059375, 3), u_center: [warp.x, warp.y], u_ratio: ratio },
      );
    });
    return layer;
  };
}

export interface Contour {
  range: number;
  intensity: number;
  speed: number;
}

export function contour(look: Contour): FilmEffect {
  return (kit, input, frame) => {
    const lines = kit.pass(
      LINES,
      { u_in: input },
      {
        u_step: [1 / (720 * (kit.width / frame.unit)), 1 / (720 * (kit.height / frame.unit))],
        u_gain: look.range * 0.93,
        u_seed: frame.time * look.speed * 2,
        u_first: LIME,
        u_second: SKY,
      },
    );
    const spread = 55 * look.intensity * (frame.unit / 720);
    const light = halo([
      [(spread * 0.2) / frame.unit, 0.5],
      [spread / frame.unit, 0.4 * look.intensity],
    ])(kit, lines, frame);
    return kit.pass(ADD, { u_in: input, u_light: light });
  };
}
