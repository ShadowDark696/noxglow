import type { FilmEffect } from "./fx";

type Knots = [number, number][];

const BLUR_KEYS: Knots = [
  [0.2667, 140],
  [0.4, 10],
  [0.5667, 50],
  [0.7, 10],
  [0.8, 40],
  [0.9333, 10],
  [1.1333, 50],
  [1.3, 10],
  [1.4333, 50],
  [1.5667, 10],
  [1.7333, 50],
  [1.8667, 10],
  [2.2333, 50],
  [2.5667, 10],
];
const LIGHT_KEYS: Knots = [
  [0.5, 1.5],
  [0.6333, 0],
  [1.3667, 1.5],
  [1.5333, 0],
  [1.6667, 1.73],
  [1.8, 0],
  [1.9667, 1.5],
  [2.1, 0],
  [2.4667, 1.5],
  [2.8, 0],
];
const FADE_KEYS: Knots = [
  [2.2333, 0.8],
  [2.5667, 0],
];
const SHOWINGS: [number, number, number][] = [
  [10 / 30, 15 / 30, 0.6],
  [19 / 30, 24 / 30, 1],
  [36 / 30, 41 / 30, 1],
  [45 / 30, 51 / 30, 0.4],
  [54 / 30, 59 / 30, 0.4],
  [69 / 30, 79 / 30, -1],
];
const LAG = 12;

export function eased(knots: Knots, at: number): number {
  if (at <= knots[0]![0]) return knots[0]![1];
  for (let index = 1; index < knots.length; index++) {
    const [toAt, to] = knots[index]!;
    const [fromAt, from] = knots[index - 1]!;
    if (at < toAt) {
      const part = (at - fromAt) / (toAt - fromAt);
      return from + (to - from) * part * part * (3 - 2 * part);
    }
  }
  return knots[knots.length - 1]![1];
}

const ZOOM = `uniform sampler2D u_in;
uniform float u_zoom;
uniform float u_light;
void main() {
  vec4 c = texture(u_in, (v_uv - 0.5) / u_zoom + 0.5);
  color = vec4(min(c.rgb * (1.0 + u_light), vec3(1.0)), c.a);
}`;

const PART = `uniform sampler2D u_in;
uniform float u_by;
void main() {
  vec2 off = vec2(u_by, 0.0) * (1.0 - v_uv) * v_uv;
  vec4 c = texture(u_in, v_uv);
  vec4 r = texture(u_in, v_uv + off);
  vec4 b = texture(u_in, v_uv - off);
  color = vec4(r.r, c.g, b.b, (r.a + c.a + b.a) / 3.0);
}`;

const STREAK = `uniform sampler2D u_in;
uniform float u_sigma;
void main() {
  vec4 sum = vec4(0.0);
  float total = 0.0;
  float reach = u_sigma * 2.5;
  for (int i = -20; i <= 20; i++) {
    float x = float(i) / 20.0 * reach;
    float w = exp(-0.5 * x * x / (u_sigma * u_sigma));
    sum += texture(u_in, v_uv + vec2(x / u_size.x, 0.0)) * w;
    total += w;
  }
  color = sum / total;
}`;

const OVER = `uniform sampler2D u_in;
uniform sampler2D u_copy;
uniform float u_opacity;
void main() {
  vec4 top = texture(u_copy, v_uv) * u_opacity;
  color = top + texture(u_in, v_uv) * (1.0 - top.a);
}`;

export interface Echo {
  size: number;
  blur: number;
  luminance: number;
  chromatic: number;
  speed: number;
}

export function echo(look: Echo): FilmEffect {
  return (kit, input, frame) => {
    const loop = (frame.time * (0.5 + 1.5 * look.speed)) % 3;
    const number = Math.round(frame.time * 30);
    const zoomed = kit.pass(
      ZOOM,
      { u_in: input },
      { u_zoom: 1 + 3.696 * look.size, u_light: eased(LIGHT_KEYS, loop) * 2 * look.luminance * 0.6 },
    );
    const parted = kit.pass(PART, { u_in: zoomed }, { u_by: -0.03 * look.chromatic });
    const sigma = ((eased(BLUR_KEYS, loop) * 2 * look.blur) / 1000 / 2.5) * frame.unit * kit.ratio;
    const ghost = sigma > 0.5 ? kit.pass(STREAK, { u_in: parted }, { u_sigma: sigma }) : parted;
    kit.keep("echo", LAG + 2, number, ghost);
    const showing = SHOWINGS.find(([from, to]) => loop >= from && loop < to);
    if (!showing || number < LAG) return input;
    const opacity = showing[2] < 0 ? eased(FADE_KEYS, loop) : showing[2];
    return kit.pass(
      OVER,
      { u_in: input, u_copy: kit.recall("echo", number - LAG) ?? ghost },
      { u_opacity: opacity },
    );
  };
}

const STORM = `uniform sampler2D u_in;
uniform float u_clock;
const float PI = 3.14159265;
float hash(float x) {
  return fract(sin(x * 127.1) * 43758.5453);
}
float wave(float x) {
  float i = floor(x);
  float f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  return (mix(hash(i), hash(i + 1.0), f) * 2.0 - 1.0) * 1.35;
}
float burst(float t) {
  float at = mod(t, 10.0);
  float into = (at - 9.5) / 0.5;
  return step(9.5, at) * into * into * into;
}
void main() {
  float t = u_clock;
  float fast = wave(sin(t) * 50.0);
  float slow = 0.02 + 0.1 * abs(wave(t / 20.0 + 3.0));
  float s1 = burst(t);
  float s2 = burst(t - 3.0);
  float s3 = burst(t - 7.0);
  float tearing = 1.0 + step(2.92, mod(t + 101.0, 3.0)) * abs(sin(PI * 12.5 * (t + 101.0))) * 14.0 * (slow + 0.3) + (s1 + s3) * 50.0 * fast;
  float sway = -wave((v_uv.y - t) * 3.0) * 0.2;
  float slip = sway * sway * sway * tearing * tearing + wave((v_uv.y - t) * 50.0) * s2 * 50.0 * fast * 0.001;
  vec2 at = vec2(fract(v_uv.x + slip), fract(v_uv.y - t * s3 * 50.0 * fast));
  float part = step(4.0, mod(t, 5.0)) * abs(sin(PI * t)) / 4.0 * slow + s2 * 5.0 * fast;
  vec2 apart = part * vec2(0.8373, 0.5467);
  vec4 cr = texture(u_in, at + apart);
  vec4 cg = texture(u_in, at);
  vec4 cb = texture(u_in, at - apart);
  float alpha = max(cg.a, max(cr.a, cb.a));
  vec3 lit = vec3(cr.r, cg.g, cb.b);
  float phase = v_uv.y * 800.0;
  lit += lit * vec3(sin(phase), cos(phase), sin(phase)) * 0.08;
  float flake = fract(sin(dot(floor(v_uv * u_size / 4.0) * t, vec2(1.389, 30.28))) * 753.39);
  float snow = flake * (slow / 5.0 + (s1 + s2 * 5.0 + s3 * 10.0) * fast);
  lit += alpha * snow;
  color = vec4(clamp(lit, vec3(0.0), vec3(alpha)), alpha);
}`;

export function storm(speed: number): FilmEffect {
  return (kit, input, frame) =>
    kit.pass(STORM, { u_in: input }, { u_clock: frame.time * (0.5 + 1.5 * speed) });
}

const EDGE_FLASH = `uniform sampler2D u_flash;
uniform sampler2D u_in;
void main() {
  vec2 edge = min(v_uv, 1.0 - v_uv);
  float inner = smoothstep(0.03, 0.14, min(edge.x, edge.y));
  color = mix(texture(u_in, v_uv), texture(u_flash, v_uv), inner);
}`;

export function framedFlash(inner: FilmEffect, after: number, ahead: number): FilmEffect {
  return (kit, input, frame) =>
    frame.time < after
      ? input
      : kit.pass(EDGE_FLASH, {
          u_flash: inner(kit, input, { ...frame, time: frame.time + ahead }),
          u_in: input,
        });
}
