import type { FilmEffect } from "./fx";
import type { FilmFrame } from "./kit";

type Rgb = [number, number, number];

const SCREEN = `uniform sampler2D u_in;
uniform sampler2D u_soft;
uniform float u_power;
uniform vec3 u_hue;
void main() {
  vec4 base = texture(u_in, v_uv);
  vec4 light = min(texture(u_soft, v_uv) * u_power, vec4(1.0));
  light.rgb *= u_hue;
  color = base + light - base * light;
}`;

export function halo(rings: [number, number][], hue: Rgb = [1, 1, 1]): FilmEffect {
  return (kit, input, frame) =>
    rings.reduce((layer, [spread, power]) => {
      const soft = kit.blur(input, spread * frame.unit);
      return kit.pass(SCREEN, { u_in: layer, u_soft: soft }, { u_power: power, u_hue: hue });
    }, input);
}

const LEAN = `uniform sampler2D u_in;
uniform float u_pivot;
uniform float u_horizon;
uniform float u_depth;
void main() {
  float off = v_uv.x - u_pivot;
  float far = 1.0 - u_depth * off;
  vec2 spot = vec2(u_pivot + off / far, u_horizon + (v_uv.y - u_horizon) / far);
  vec2 inside = step(vec2(0.0), spot) * step(spot, vec2(1.0));
  color = texture(u_in, spot) * inside.x * inside.y;
}`;

export interface LeanPose {
  pivot: number;
  horizon: number;
  depth: number;
}

export function lean(pose: (frame: FilmFrame) => LeanPose): FilmEffect {
  return (kit, input, frame) => {
    const now = pose(frame);
    return kit.pass(
      LEAN,
      { u_in: input },
      { u_pivot: now.pivot, u_horizon: now.horizon, u_depth: now.depth },
    );
  };
}

const RIM = `uniform sampler2D u_in;
uniform sampler2D u_soft;
uniform float u_fill;
void main() {
  vec4 base = texture(u_in, v_uv);
  float edge = texture(u_soft, v_uv).a;
  color = vec4(base.rgb, mix(base.a, base.a + edge - base.a * edge, u_fill));
}`;

const HOT = `uniform sampler2D u_in;
uniform float u_cut;
void main() {
  vec4 base = texture(u_in, v_uv);
  vec3 above = max(base.rgb - u_cut, vec3(0.0)) / max(1.0 - u_cut, 0.0001);
  float keep = (above.r + above.g + above.b) / max(base.r + base.g + base.b, 0.000001);
  color = vec4(base.rgb * keep, base.a);
}`;

const PRISM = `uniform sampler2D u_in;
uniform sampler2D u_red;
uniform sampler2D u_green;
uniform sampler2D u_blue;
uniform float u_gain;
void main() {
  vec4 base = texture(u_in, v_uv);
  vec3 spill = min(vec3(texture(u_red, v_uv).r, texture(u_green, v_uv).g, texture(u_blue, v_uv).b) * u_gain, vec3(1.0));
  vec3 mixed = base.rgb + spill - base.rgb * spill;
  color = vec4(mixed, max(base.a, max(mixed.r, max(mixed.g, mixed.b))));
}`;

export function sheen(fill: number, spread: number, burst = 0): FilmEffect {
  return (kit, input, frame) => {
    let layer = input;
    const edge = (0.004 + 0.02 * spread) * frame.unit;
    if (fill > 0 && edge > 0.01) {
      layer = kit.pass(RIM, { u_in: input, u_soft: kit.blur(input, edge) }, { u_fill: fill });
    }
    const gain = 2.2 * burst;
    if (gain <= 0 || spread <= 0) return layer;
    const hot = kit.pass(HOT, { u_in: layer }, { u_cut: fill });
    const reach = (0.2 * spread * frame.width) / 2.4;
    return kit.pass(
      PRISM,
      {
        u_in: layer,
        u_red: kit.blur(hot, reach),
        u_green: kit.blur(hot, reach * 1.2),
        u_blue: kit.blur(hot, reach * 1.4),
      },
      { u_gain: gain },
    );
  };
}

const FRINGE = `uniform sampler2D u_in;
uniform float u_gap;
void main() {
  vec2 nudge = vec2(u_gap / u_size.x, 0.0);
  vec4 left = texture(u_in, v_uv - nudge);
  vec4 mid = texture(u_in, v_uv);
  vec4 right = texture(u_in, v_uv + nudge);
  color = vec4(left.r, mid.g, right.b, max(mid.a, max(left.a, right.a)));
}`;

export function fringe(amount: number): FilmEffect {
  return (kit, input, frame) =>
    kit.pass(FRINGE, { u_in: input }, { u_gap: ((amount * frame.unit) / 1000) * kit.ratio });
}

const WOBBLE = `uniform sampler2D u_in;
uniform float u_unit;
uniform float u_drift;
uniform float u_jitter;
uniform float u_clock;
uniform float u_tick;
float grain(vec3 at) {
  at = fract(at * vec3(0.1031, 0.103, 0.0973));
  at += dot(at, at.yzx + 33.33);
  return fract((at.x + at.y) * at.z);
}
float field(vec3 at) {
  vec3 cell = floor(at);
  vec3 part = fract(at);
  part = part * part * (3.0 - 2.0 * part);
  float near = mix(mix(grain(cell), grain(cell + vec3(1, 0, 0)), part.x), mix(grain(cell + vec3(0, 1, 0)), grain(cell + vec3(1, 1, 0)), part.x), part.y);
  float far = mix(mix(grain(cell + vec3(0, 0, 1)), grain(cell + vec3(1, 0, 1)), part.x), mix(grain(cell + vec3(0, 1, 1)), grain(cell + vec3(1, 1, 1)), part.x), part.y);
  return mix(near, far, part.z) * 2.0 - 1.0;
}
void main() {
  vec2 spot = v_uv * u_size / u_unit;
  float slow = u_clock * 3.4;
  vec2 drift = vec2(field(vec3(spot * 5.0, slow)), field(vec3(spot * 5.0 + 19.0, slow + 7.0))) * u_drift;
  vec2 jitter = vec2(field(vec3(spot * 42.0, u_tick)), field(vec3(spot * 42.0 + 31.0, u_tick + 11.0))) * u_jitter;
  color = texture(u_in, v_uv + (drift + jitter) * u_unit / u_size);
}`;

export function wobble(drift: number, jitter: number): FilmEffect {
  return (kit, input, frame) =>
    kit.pass(
      WOBBLE,
      { u_in: input },
      {
        u_unit: frame.unit * kit.ratio,
        u_drift: drift,
        u_jitter: jitter,
        u_clock: frame.time % 600,
        u_tick: Math.floor(frame.time * 30) % 997,
      },
    );
}

const TAPE = `uniform sampler2D u_in;
uniform float u_cell;
uniform float u_lag;
uniform float u_smear;
uniform vec3 u_gain;
vec4 block(vec2 px) {
  return texture(u_in, ((floor(px / u_cell) + 0.5) * u_cell) / u_size);
}
vec4 bleed(vec2 px) {
  return 0.25 * block(px - vec2(u_smear, 0.0)) + 0.5 * block(px) + 0.25 * block(px + vec2(u_smear, 0.0));
}
void main() {
  vec2 px = v_uv * u_size;
  vec4 now = bleed(px);
  vec4 behind = bleed(px - vec2(u_lag, 0.0));
  color = vec4(now.r * u_gain.r, now.g * u_gain.g, behind.b * u_gain.b, max(now.a, behind.a));
}`;

export interface TapeLook {
  cell: number;
  lag: number;
  smear: number;
  gain: Rgb;
}

export function tape(look: TapeLook): FilmEffect {
  return (kit, input, frame) => {
    const px = frame.unit * kit.ratio;
    return kit.pass(
      TAPE,
      { u_in: input },
      {
        u_cell: Math.max(1, look.cell * px),
        u_lag: look.lag * px,
        u_smear: look.smear * px,
        u_gain: look.gain,
      },
    );
  };
}
