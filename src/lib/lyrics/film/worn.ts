import type { FilmEffect, FxKit, Layer } from "./fx";
import { tone, type Curves } from "./grade";
import type { FilmFrame } from "./kit";

const TAPE_CURVES: Curves = [
  [0.02, 0.098, 0.255, 0.455, 0.631, 0.741, 0.843, 0.941, 1],
  [0.012, 0.106, 0.267, 0.471, 0.643, 0.757, 0.843, 0.937, 1],
  [0.02, 0.118, 0.29, 0.49, 0.651, 0.757, 0.847, 0.941, 1],
];
const LENS_CURVES: Curves = [
  [0, 0.027, 0.271, 0.522, 0.71, 0.82, 0.918, 1, 1],
  [0, 0.027, 0.282, 0.51, 0.682, 0.8, 0.906, 1, 1],
  [0, 0.098, 0.306, 0.522, 0.71, 0.824, 0.929, 1, 1],
];
const BASE_HEIGHT = 720;
const SHIFTS: [number, number, number][] = [
  [1, 0, 0],
  [0, 1, 0],
  [0, 0, 1],
  [1, 1, 0],
  [1, 0, 1],
  [0, 1, 1],
];

const SMEAR = `uniform sampler2D u_in;
uniform float u_width;
void main() {
  vec4 sum = vec4(0.0);
  float total = 0.0;
  float reach = max(u_width, 1.0);
  for (int i = -8; i <= 8; i++) {
    float t = float(i) / 8.0;
    float w = 1.0 - abs(t);
    sum += texture(u_in, v_uv + vec2(t * reach / u_size.x, 0.0)) * w;
    total += w;
  }
  color = sum / total;
}`;

const JOIN = `uniform sampler2D u_luma;
uniform sampler2D u_chroma;
vec3 shown(vec4 c) {
  return pow(clamp(c.rgb / max(c.a, 0.0001), 0.0, 1.0), vec3(0.4545));
}
float light(vec3 c) {
  return (max(c.r, max(c.g, c.b)) + min(c.r, min(c.g, c.b))) * 0.5;
}
void main() {
  vec4 l = texture(u_luma, v_uv);
  vec3 bright = shown(l);
  vec3 hue = shown(texture(u_chroma, v_uv));
  float from = light(bright);
  float to = light(hue);
  float room = (1.0 - abs(2.0 * from - 1.0)) / max(1.0 - abs(2.0 * to - 1.0), 0.0001);
  vec3 rgb = clamp(from + (hue - to) * room, 0.0, 1.0);
  color = vec4(pow(rgb, vec3(2.2)) * l.a, l.a);
}`;

const SPREAD = `uniform sampler2D u_in;
uniform vec3 u_shift;
uniform float u_amount;
void main() {
  vec4 c = texture(u_in, v_uv);
  vec3 moved = vec3(texture(u_in, v_uv + vec2(u_shift.r, 0.0)).r, texture(u_in, v_uv + vec2(u_shift.g, 0.0)).g, texture(u_in, v_uv + vec2(u_shift.b, 0.0)).b);
  vec3 a = pow(c.rgb, vec3(0.4545));
  vec3 b = pow(moved, vec3(0.4545));
  color = vec4(pow(max(a + (b - a) * u_amount, vec3(0.0)), vec3(2.2)), c.a);
}`;

const CRISP = `uniform sampler2D u_in;
uniform sampler2D u_small;
uniform sampler2D u_wide;
float pushed(float e) {
  float v = e;
  for (int i = 0; i < 3; i++) v = e < 0.5 ? 2.0 * v * e : 1.0 - 2.0 * (1.0 - v) * (1.0 - e);
  return v;
}
void main() {
  vec4 c = texture(u_in, v_uv);
  vec3 edge = texture(u_small, v_uv).rgb - texture(u_wide, v_uv).rgb;
  edge *= smoothstep(0.0, 0.05, dot(abs(edge), vec3(0.299, 0.587, 0.114)));
  edge *= pow(abs(edge) + 0.00001, vec3(0.2));
  vec3 mid = edge * 0.5 + 0.5;
  vec3 back = vec3(pushed(mid.r), pushed(mid.g), pushed(mid.b));
  color = vec4(clamp(c.rgb + (back - 0.5) * 2.0, 0.0, 1.0), c.a);
}`;

export interface TapeWear {
  blur: number;
  sharpen: number;
  chromatic: number;
  color: number;
  filter: number;
}

export function worn(wear: TapeWear): FilmEffect {
  const grade = tone(TAPE_CURVES, wear.filter * 0.5);
  const shift = SHIFTS[Math.min(5, Math.floor(wear.color * 6))]!;
  const once = (kit: FxKit, input: Layer, frame: FilmFrame) => {
    const scale = frame.unit / BASE_HEIGHT;
    let base = input;
    if (wear.sharpen > 0) {
      const small = kit.blur(input, 0.03 * wear.sharpen * 8 * scale);
      const wide = kit.blur(small, 0.9 * wear.sharpen * 3 * scale);
      base = kit.pass(CRISP, { u_in: input, u_small: small, u_wide: wide });
    }
    const luma = kit.pass(SMEAR, { u_in: base }, { u_width: (1 / (0.2 + 0.4 * (1 - wear.blur))) * scale });
    const chroma = kit.pass(
      SMEAR,
      { u_in: base },
      { u_width: (1 / (0.04 + 0.08 * (1 - wear.blur))) * scale },
    );
    const joined = kit.pass(JOIN, { u_luma: luma, u_chroma: chroma });
    const spread = kit.pass(
      SPREAD,
      { u_in: joined },
      { u_shift: shift.map((part) => (part * 2 * scale) / kit.width), u_amount: wear.chromatic },
    );
    return grade(kit, spread, frame);
  };
  return (kit, input, frame) => once(kit, once(kit, input, frame), frame);
}

const STAIN = `uniform sampler2D u_in;
uniform float u_tick;
uniform float u_split;
uniform float u_stain;
float hash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
float patchy(vec2 p, float tick) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  vec2 drift = tick * vec2(3.1, 5.7);
  float a = hash(i + drift);
  float b = hash(i + vec2(1.0, 0.0) + drift);
  float c = hash(i + vec2(0.0, 1.0) + drift);
  float d = hash(i + vec2(1.0, 1.0) + drift);
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}
void main() {
  float wander = hash(vec2(u_tick, 2.0)) * 2.0 - 1.0;
  float other = hash(vec2(u_tick, 5.0)) * 2.0 - 1.0;
  vec4 c = texture(u_in, v_uv);
  float r = texture(u_in, v_uv + vec2(u_split * wander, 0.0)).r;
  float b = texture(u_in, v_uv - vec2(u_split * other, 0.0)).b;
  float blot = smoothstep(0.55, 0.85, patchy(v_uv * vec2(22.0, 16.0), u_tick));
  color = vec4(r, c.g, b * (1.0 - u_stain * blot), c.a);
}`;

export function stained(split: number, stain: number, speed: number): FilmEffect {
  return (kit, input, frame) =>
    kit.pass(
      STAIN,
      { u_in: input },
      { u_tick: Math.floor(frame.time * speed), u_split: split, u_stain: stain },
    );
}

export function lensScale(ratio: number, size: number): number {
  const long = Math.max(ratio, 1 / ratio);
  const [low, high] = long < 1.1 ? [1.4, 2.1] : long < 1.4 ? [1, 2.5] : long < 1.6 ? [0.9, 2.6] : [0.7, 2.8];
  return (1 - size) * high + low;
}

const FISHEYE = `uniform sampler2D u_in;
uniform float u_power;
uniform float u_view;
uniform float u_scale;
void main() {
  vec2 p = (v_uv - 0.5) * u_view;
  float open = step(length(p) * u_scale, 0.707);
  vec2 fit = u_size / max(u_size.x, u_size.y);
  vec2 d = p * fit;
  float r = max(length(d), 0.00001);
  float reach = tan(min(r * u_power, 1.56)) / tan(u_power);
  vec2 at = (d / r * reach / fit) * u_scale + 0.5;
  float inside = step(0.0, at.x) * step(at.x, 1.0) * step(0.0, at.y) * step(at.y, 1.0);
  color = texture(u_in, at) * open * inside;
}`;

export interface Fisheye {
  distortion: number;
  filter?: number;
  range: number;
  size: number;
}

export function fisheye(lens: Fisheye): FilmEffect {
  const grade = tone(LENS_CURVES, lens.filter ?? 0);
  return (kit, input, frame) =>
    kit.pass(
      FISHEYE,
      { u_in: grade(kit, input, frame) },
      {
        u_power: Math.PI * ((4.5 * lens.distortion + 0.1) / 10),
        u_view: 1 / (0.6 * lens.range + 0.7),
        u_scale: lensScale(kit.width / kit.height, lens.size),
      },
    );
}

const RASTER = `uniform sampler2D u_in;
uniform float u_lines;
uniform float u_grain;
uniform float u_time;
float hash(float x) {
  return fract(sin(x * 127.1) * 43758.5453);
}
float wave(float x) {
  float i = floor(x);
  float f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  return mix(hash(i), hash(i + 1.0), f) * 2.0 - 1.0;
}
void main() {
  float loop = mod(u_time, 1.5);
  float sway = -wave((v_uv.y - loop) * 3.0) * 0.2;
  vec4 c = texture(u_in, vec2(v_uv.x + sway * sway * sway, v_uv.y));
  float phase = v_uv.y * 400.0;
  vec3 stripe = vec3(sin(phase), cos(phase), sin(phase));
  vec3 lit = c.rgb * (1.0 + stripe * 0.36 * u_lines);
  float speck = fract(sin(dot(floor(v_uv * u_size / 4.0), vec2(1.389, 30.28)) * (loop + 0.37)) * 753.39);
  lit += c.a * speck * u_grain;
  color = vec4(min(lit, vec3(c.a)), c.a);
}`;

const BOWL = `uniform sampler2D u_in;
uniform float u_bend;
uniform float u_frame;
void main() {
  vec2 d = (v_uv - 0.5) * 2.0;
  vec2 bowed = d * (1.0 + (abs(d.yx) / u_bend) * (abs(d.yx) / u_bend));
  vec2 at = bowed * 0.5 + 0.5;
  vec4 c = texture(u_in, at);
  if (at.x <= 0.0 || at.y <= 0.0 || at.x >= 1.0 || at.y >= 1.0) c = vec4(0.0);
  vec2 edge = min(v_uv, 1.0 - v_uv);
  float rows = 0.87 * exp(-edge.y * 24.0);
  float columns = 0.88 * exp(-edge.x * 16.0);
  float corner = smoothstep(0.42, 0.72, length(v_uv - 0.5));
  float rim = max(1.0 - (1.0 - rows) * (1.0 - columns), corner) * u_frame;
  color = vec4(c.rgb * (1.0 - rim), c.a);
}`;

export interface Screen {
  bend: number;
  frame: number;
  lines: number;
  grain?: number;
}

export function screen(set: Screen): FilmEffect {
  return (kit, input, frame) => {
    const striped = kit.pass(
      RASTER,
      { u_in: input },
      { u_lines: set.lines, u_grain: set.grain ?? 0.02, u_time: frame.time },
    );
    return kit.pass(BOWL, { u_in: striped }, { u_bend: 3.8 - set.bend, u_frame: set.frame });
  };
}
