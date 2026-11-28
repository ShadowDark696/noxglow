import type { FilmEffect } from "./fx";

const FIELD = `uniform float u_cells;
uniform float u_clock;
uniform float u_steep;
vec3 corner(vec3 cell) {
  vec3 h = fract(sin(vec3(dot(cell, vec3(127.1, 311.7, 74.7)), dot(cell, vec3(269.5, 183.3, 246.1)), dot(cell, vec3(113.5, 271.9, 124.6)))) * 43758.5453);
  return normalize(h * 2.0 - 1.0 + 0.0001);
}
float wave(vec3 p) {
  vec3 cell = floor(p);
  vec3 f = p - cell;
  vec3 w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  float sum = 0.0;
  for (int i = 0; i < 8; i++) {
    vec3 o = vec3(float(i & 1), float((i >> 1) & 1), float((i >> 2) & 1));
    vec3 q = mix(1.0 - w, w, o);
    sum += q.x * q.y * q.z * dot(corner(cell + o), f - o);
  }
  return sum;
}
vec2 slope(vec3 p) {
  const float e = 0.05;
  return vec2(wave(p + vec3(e, 0.0, 0.0)) - wave(p - vec3(e, 0.0, 0.0)), wave(p + vec3(0.0, e, 0.0)) - wave(p - vec3(0.0, e, 0.0))) / (2.0 * e) * 3.21;
}
void main() {
  vec2 at = u_cells * v_uv;
  float t = 0.5 * u_clock;
  float z = 0.125 * t;
  vec2 g = slope(vec3(at + vec2(t, 0.5), z)) + slope(vec3(at - vec2(t, 0.5), z)) + slope(vec3(at + vec2(0.5, t), z + 3.0)) + slope(vec3(at - vec2(0.5, t), z + 3.0));
  vec3 bend = normalize(vec3(g, u_steep));
  color = vec4(bend.xy * 0.5 + 0.5, 0.0, 1.0);
}`;

const BENT = `uniform sampler2D u_in;
uniform sampler2D u_field;
uniform vec2 u_reach;
uniform float u_bob;
vec2 mirrored(vec2 p) {
  return abs(mod(p - 1.0, 2.0) - 1.0);
}
void main() {
  vec2 bend = texture(u_field, v_uv).rg * 2.0 - 1.0;
  color = texture(u_in, mirrored(v_uv + vec2(0.0, u_bob) + u_reach * bend));
}`;

export interface Ripple {
  distortion: number;
  intensity: number;
  size: number;
  speed: number;
}

export function ripple(look: Ripple): FilmEffect {
  return (kit, input, frame) => {
    const clock = (frame.time - 1) * look.speed * 10 + 1;
    const field = kit.pass(
      FIELD,
      {},
      { u_cells: 5 * look.size, u_clock: clock, u_steep: 10 - 5 * look.distortion },
    );
    const reach = ((16 * look.distortion * frame.unit) / 720) * kit.ratio;
    return kit.pass(
      BENT,
      { u_in: input, u_field: field },
      { u_reach: [reach / kit.width, reach / kit.height], u_bob: Math.sin(clock) * look.intensity * 0.05 },
    );
  };
}

const TREMBLES = [
  [0.1, -1],
  [0.6, -0.5],
  [-0.6, -0.4],
  [-0.5, 0.5],
  [-0.1, 0.3],
  [-0.4, -0.1],
  [0.5, 0.6],
  [0, 0],
];

const BANDS = `uniform sampler2D u_in;
uniform float u_pull;
uniform float u_at;
uniform vec2 u_tremble;
uniform float u_band;
uniform float u_fall;
uniform float u_rise;
uniform float u_phase;
void main() {
  float place = mod(v_uv.y - u_at - u_phase, u_band);
  float rise = exp(-(u_band - place) / (u_rise * 0.5));
  float fall = 1.0 - smoothstep(0.0, u_fall, place);
  float band = max(rise, fall);
  float wave = sin(6.2832 * (v_uv.y * 6.4 - u_time)) * 0.00042;
  vec2 at = v_uv + u_tremble + vec2(wave, 0.0);
  at.x += (0.5 - v_uv.x) * 2.0 * u_pull * band;
  color = texture(u_in, at);
}`;

export function bands(strength: number, speed: number): FilmEffect {
  return (kit, input, frame) => {
    const shake = TREMBLES[Math.floor((frame.time % 1) * TREMBLES.length)]!;
    return kit.pass(
      BANDS,
      { u_in: input },
      {
        u_pull: strength,
        u_at: frame.time * speed,
        u_tremble: [shake[0]! * 0.0025, shake[1]! * 0.0023],
        u_band: 0.345,
        u_fall: 0.0084,
        u_rise: 0.035,
        u_phase: 0.175,
      },
    );
  };
}

const PULSE: [number, number][] = [
  [0, 0],
  [0.2, 0],
  [0.3, -0.1],
  [0.5333, 0.1],
  [0.6333, 0],
  [0.7, 0.05],
  [0.8, -0.05],
  [1, 0],
];

function pulse(at: number): number {
  for (let index = 1; index < PULSE.length; index++) {
    const [toAt, to] = PULSE[index]!;
    const [fromAt, from] = PULSE[index - 1]!;
    if (at < toAt) return from + ((to - from) * (at - fromAt)) / (toAt - fromAt);
  }
  return 0;
}

const VEIL = `uniform sampler2D u_in;
uniform float u_gain;
uniform float u_veil;
void main() {
  vec4 c = texture(u_in, v_uv);
  c.rgb = min(c.rgb * u_gain, vec3(c.a));
  float lines = 1.0 + 0.11 * sin(v_uv.y * 6.2832 * 36.0) + 0.1 * sin(v_uv.y * 6.2832 * 2.0 + 2.2);
  vec4 veil = vec4(vec3(0.52 * lines) * u_veil, u_veil);
  color = c + veil * (1.0 - c.a);
}`;

export function veil(amount: number, rate: number): FilmEffect {
  return (kit, input, frame) =>
    kit.pass(
      VEIL,
      { u_in: input },
      { u_gain: Math.pow(2, pulse((frame.time * rate) % 1) / 2.2), u_veil: amount },
    );
}

const GRAIN = `uniform sampler2D u_in;
uniform float u_grain;
uniform float u_hue;
uniform float u_chroma;
uniform float u_lift;
uniform float u_offset;
uniform float u_tick;
float hash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
float soft(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0)), f.x), f.y);
}
vec3 turned(vec3 c, float by) {
  float a = by * 6.2832;
  vec3 k = vec3(0.57735);
  return c * cos(a) + cross(k, c) * sin(a) + k * dot(k, c) * (1.0 - cos(a));
}
void main() {
  vec4 c = texture(u_in, v_uv);
  if (c.a <= 0.001) {
    color = c;
    return;
  }
  vec3 s = c.rgb / c.a;
  vec2 cell = floor(v_uv * u_size / 2.0);
  float n = hash(cell + u_tick * 3.7) - 0.5;
  s += n * u_grain * 4.0 * s * (1.0 - s);
  vec2 patchAt = v_uv * u_size / 100.0;
  s = turned(s, (soft(patchAt + u_tick * 0.13) - 0.5) * u_hue * 0.2);
  float grey = dot(s, vec3(0.299, 0.587, 0.114));
  s = mix(vec3(grey), s, 1.0 + (soft(patchAt * 1.7 - u_tick * 0.11) - 0.5) * u_chroma * 4.0);
  s = pow(max(s, vec3(0.0)), vec3(2.2)) * u_lift;
  s = pow(s, vec3(0.4545)) + u_offset;
  color = vec4(clamp(s, 0.0, 1.0) * c.a, c.a);
}`;

export interface Stock {
  grain: number;
  hue: number;
  chroma: number;
  lift: number;
  offset: number;
}

export function stock(look: Stock): FilmEffect {
  return (kit, input, frame) =>
    kit.pass(
      GRAIN,
      { u_in: input },
      {
        u_grain: look.grain,
        u_hue: look.hue,
        u_chroma: look.chroma,
        u_lift: Math.pow(2, look.lift),
        u_offset: look.offset,
        u_tick: Math.floor(frame.time * 30),
      },
    );
}

const MELT = `uniform sampler2D u_in;
uniform float u_gain;
uniform vec2 u_drift;
void main() {
  vec2 at = (v_uv - 0.5) / 1.05 + 0.5 + u_drift;
  vec4 c = texture(u_in, at);
  float edge = smoothstep(0.32, 0.56, c.a);
  vec3 plain = c.a > 0.001 ? c.rgb / c.a : vec3(0.0);
  color = vec4(plain * edge * u_gain, edge);
}`;

export interface Melt {
  least: number;
  most: number;
  period: number;
  gain: number;
}

export function melt(look: Melt): FilmEffect {
  return (kit, input, frame) => {
    const turn = (frame.time / look.period) * Math.PI * 2;
    const swell = 0.5 + 0.5 * Math.sin(turn - 1.2);
    const soft = kit.blur(input, (look.least + (look.most - look.least) * swell) * frame.unit);
    return kit.pass(
      MELT,
      { u_in: soft },
      { u_gain: look.gain, u_drift: [0.003 * Math.sin(turn), 0.004 * Math.cos(turn)] },
    );
  };
}
