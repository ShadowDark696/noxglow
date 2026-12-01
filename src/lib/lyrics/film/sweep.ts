import type { FilmEffect } from "./fx";

const WAVES = `uniform sampler2D u_in;
uniform float u_cells;
uniform float u_clock;
uniform float u_steep;
uniform vec2 u_reach;
uniform float u_bob;
vec2 mirrored(vec2 p) {
  return 1.0 - abs(1.0 - mod(p, 2.0));
}
void main() {
  vec2 p = v_uv * u_cells * 6.2832;
  vec2 push = vec2(0.0);
  for (int i = 0; i < 6; i++) {
    float k = float(i);
    float turn = fract(sin(k * 12.9898) * 43758.5453) * 6.2832;
    vec2 heading = vec2(cos(turn), sin(turn));
    float tight = 0.6 + 0.25 * k;
    float drift = (0.7 + 0.2 * k) * (mod(k, 2.0) * 2.0 - 1.0);
    push += heading * cos(dot(heading, p) * tight + u_clock * drift + k * 1.7) / tight;
  }
  push /= u_steep * 0.35;
  color = texture(u_in, mirrored(v_uv + vec2(0.0, u_bob) + u_reach * push));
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
    const reach = ((16 * look.distortion * frame.unit) / 720) * kit.ratio;
    return kit.pass(
      WAVES,
      { u_in: input },
      {
        u_cells: 5 * look.size,
        u_clock: clock * 0.5,
        u_steep: 10 - 5 * look.distortion,
        u_reach: [reach / kit.width, reach / kit.height],
        u_bob: Math.sin(clock) * look.intensity * 0.05,
      },
    );
  };
}

function jolt(seed: number): [number, number] {
  const a = Math.sin(seed * 91.17 + 3.1) * 15731.7;
  const b = Math.sin(seed * 47.31 + 8.7) * 27183.3;
  return [(a - Math.floor(a)) * 2 - 1, (b - Math.floor(b)) * 2 - 1];
}

const BANDS = `uniform sampler2D u_in;
uniform float u_pull;
uniform float u_at;
uniform vec2 u_jolt;
void main() {
  const float period = 0.33;
  float place = fract((v_uv.y - u_at) / period) * period;
  float lead = smoothstep(0.0, 0.006, place) * exp(-place / 0.012);
  float trail = exp(-(period - place) / 0.02);
  float band = max(lead, trail);
  float shiver = sin(6.2832 * (v_uv.y * 6.0 - u_time * 1.1)) * 0.0004;
  vec2 at = v_uv + u_jolt + vec2(shiver, 0.0);
  at.x += (0.5 - v_uv.x) * 2.0 * u_pull * band;
  color = texture(u_in, at);
}`;

export function bands(strength: number, speed: number): FilmEffect {
  return (kit, input, frame) => {
    const [x, y] = jolt(Math.floor(frame.time * 8));
    return kit.pass(
      BANDS,
      { u_in: input },
      { u_pull: strength, u_at: frame.time * speed, u_jolt: [x * 0.0022, y * 0.002] },
    );
  };
}

const VEIL = `uniform sampler2D u_in;
uniform float u_gain;
uniform float u_veil;
void main() {
  vec4 c = texture(u_in, v_uv);
  c.rgb = min(c.rgb * u_gain, vec3(c.a));
  float rows = 1.0 + 0.1 * cos(v_uv.y * 6.2832 * 40.0) + 0.08 * cos(v_uv.y * 6.2832 * 1.5 + 1.3);
  vec4 haze = vec4(vec3(0.5 * rows) * u_veil, u_veil);
  color = c + haze * (1.0 - c.a);
}`;

export function veil(amount: number, rate: number): FilmEffect {
  return (kit, input, frame) => {
    const phase = (frame.time * rate) % 1;
    const gain = Math.pow(2, 0.045 * Math.sin(phase * Math.PI * 4) * (1 - phase));
    return kit.pass(VEIL, { u_in: input }, { u_gain: gain, u_veil: amount });
  };
}

const GRAIN = `uniform sampler2D u_in;
uniform float u_grain;
uniform float u_hue;
uniform float u_chroma;
uniform float u_lift;
uniform float u_offset;
uniform float u_tick;
const mat3 TO_YIQ = mat3(0.299, 0.596, 0.211, 0.587, -0.274, -0.523, 0.114, -0.322, 0.312);
const mat3 TO_RGB = mat3(1.0, 1.0, 1.0, 0.956, -0.272, -1.106, 0.621, -0.647, 1.703);
float speck(vec2 p) {
  return fract(sin(dot(p, vec2(23.14, 91.73))) * 31718.9);
}
float cloud(vec2 p) {
  vec2 i = floor(p);
  vec2 f = smoothstep(0.0, 1.0, fract(p));
  float a = mix(speck(i), speck(i + vec2(1.0, 0.0)), f.x);
  float b = mix(speck(i + vec2(0.0, 1.0)), speck(i + vec2(1.0, 1.0)), f.x);
  return mix(a, b, f.y);
}
void main() {
  vec4 c = texture(u_in, v_uv);
  if (c.a <= 0.001) {
    color = c;
    return;
  }
  vec3 s = c.rgb / c.a;
  float n = speck(floor(v_uv * u_size / 2.0) + u_tick * vec2(5.3, 2.9)) - 0.5;
  s += n * u_grain * 4.0 * s * (1.0 - s);
  vec2 patchAt = v_uv * u_size / 100.0;
  vec3 yiq = TO_YIQ * s;
  float angle = (cloud(patchAt + u_tick * 0.13) - 0.5) * u_hue * 1.26;
  float richer = 1.0 + (cloud(patchAt * 1.7 - u_tick * 0.11) - 0.5) * u_chroma * 4.0;
  vec2 iq = mat2(cos(angle), sin(angle), -sin(angle), cos(angle)) * yiq.yz * richer;
  s = TO_RGB * vec3(yiq.x, iq);
  s = pow(pow(max(s, vec3(0.0)), vec3(2.2)) * u_lift, vec3(1.0 / 2.2)) + u_offset;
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

const GOO = `uniform sampler2D u_in;
uniform float u_gain;
uniform vec2 u_drift;
void main() {
  vec4 c = texture(u_in, (v_uv - 0.5) * 0.95 + 0.5 + u_drift);
  float body = smoothstep(0.3, 0.58, c.a);
  vec3 plain = c.a > 0.001 ? c.rgb / c.a : vec3(0.0);
  color = vec4(plain * body * u_gain, body);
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
    const swell = 0.5 - 0.5 * Math.cos(turn);
    const soft = kit.blur(input, (look.least + (look.most - look.least) * swell) * frame.unit);
    return kit.pass(
      GOO,
      { u_in: soft },
      { u_gain: look.gain, u_drift: [0.0035 * Math.sin(turn * 1.5), 0.0035 * Math.cos(turn)] },
    );
  };
}
