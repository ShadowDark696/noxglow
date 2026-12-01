import type { FilmEffect } from "./fx";
import { tone, type Curves } from "./grade";

const BASE_HEIGHT = 720;

function shaped(lift: [number, number, number], knee: number): Curves {
  const channel = (floor: number) =>
    Array.from({ length: 9 }, (_, at) => {
      const soft = (1 - Math.exp((-at / 8) * knee)) / (1 - Math.exp(-knee));
      return Math.min(1, floor + (1 - floor) * soft);
    });
  return [channel(lift[0]), channel(lift[1]), channel(lift[2])];
}

const TAPE_GRADE = shaped([0.02, 0.014, 0.024], 1.9);
const LENS_GRADE = shaped([0, 0, 0.05], 2.4);

const TAPE = `uniform sampler2D u_in;
uniform float u_luma;
uniform float u_chroma;
uniform float u_offset;
const mat3 TO_YIQ = mat3(0.299, 0.596, 0.211, 0.587, -0.274, -0.523, 0.114, -0.322, 0.312);
const mat3 TO_RGB = mat3(1.0, 1.0, 1.0, 0.956, -0.272, -1.106, 0.621, -0.647, 1.703);
vec4 plain(vec2 at) {
  vec4 c = texture(u_in, at);
  return vec4(c.rgb / max(c.a, 0.0001), c.a);
}
void main() {
  float y = 0.0;
  float alpha = 0.0;
  vec2 iq = vec2(0.0);
  float wy = 0.0;
  float wc = 0.0;
  for (int i = -10; i <= 10; i++) {
    float t = float(i) / 10.0;
    float g = exp(-t * t * 3.0);
    vec4 near = plain(v_uv + vec2(t * u_luma / u_size.x, 0.0));
    y += dot(near.rgb, vec3(0.299, 0.587, 0.114)) * near.a * g;
    alpha += near.a * g;
    wy += g;
    vec4 far = plain(v_uv + vec2((t * u_chroma + u_offset) / u_size.x, 0.0));
    iq += (TO_YIQ * far.rgb).yz * far.a * g;
    wc += far.a * g;
  }
  float luma = y / max(alpha, 0.0001);
  alpha /= wy;
  vec2 chroma = iq / max(wc, 0.0001);
  vec3 rgb = clamp(TO_RGB * vec3(luma, chroma), 0.0, 1.0);
  color = vec4(rgb * alpha, alpha);
}`;

const EDGE = `uniform sampler2D u_in;
uniform sampler2D u_soft;
uniform float u_amount;
void main() {
  vec4 c = texture(u_in, v_uv);
  vec3 detail = c.rgb - texture(u_soft, v_uv).rgb;
  vec3 rung = sign(detail) * pow(abs(detail), vec3(0.8));
  color = vec4(clamp(c.rgb + rung * u_amount, vec3(0.0), vec3(c.a)), c.a);
}`;

const FRINGE = `uniform sampler2D u_in;
uniform float u_push;
uniform float u_amount;
void main() {
  vec4 c = texture(u_in, v_uv);
  float r = texture(u_in, v_uv + vec2(u_push, 0.0)).r;
  float b = texture(u_in, v_uv - vec2(u_push * 0.6, 0.0)).b;
  vec3 split = min(vec3(r, c.g, b), vec3(c.a));
  color = vec4(mix(c.rgb, split, u_amount), c.a);
}`;

export interface TapeWear {
  blur: number;
  sharpen: number;
  chromatic: number;
  color: number;
  filter: number;
}

export function worn(wear: TapeWear): FilmEffect {
  const grade = tone(TAPE_GRADE, wear.filter);
  return (kit, input, frame) => {
    const scale = frame.unit / BASE_HEIGHT;
    let base = input;
    if (wear.sharpen > 0) {
      const soft = kit.blur(input, (1 + 2 * wear.sharpen) * scale);
      base = kit.pass(EDGE, { u_in: input, u_soft: soft }, { u_amount: 1.6 * wear.sharpen });
    }
    const tape = kit.pass(
      TAPE,
      { u_in: base },
      {
        u_luma: (2 + 5 * wear.blur) * scale,
        u_chroma: (12 + 26 * wear.blur) * scale,
        u_offset: (1 + 5 * wear.color) * scale,
      },
    );
    const fringe = kit.pass(
      FRINGE,
      { u_in: tape },
      { u_push: (3 * scale) / kit.width, u_amount: wear.chromatic },
    );
    return grade(kit, fringe, frame);
  };
}

const STAIN = `uniform sampler2D u_in;
uniform float u_tick;
uniform float u_split;
uniform float u_stain;
float cell(vec2 p) {
  return fract(sin(dot(p, vec2(41.3, 289.1))) * 15731.7);
}
float cloud(vec2 p) {
  vec2 i = floor(p);
  vec2 f = smoothstep(0.0, 1.0, fract(p));
  float a = mix(cell(i), cell(i + vec2(1.0, 0.0)), f.x);
  float b = mix(cell(i + vec2(0.0, 1.0)), cell(i + vec2(1.0, 1.0)), f.x);
  return mix(a, b, f.y);
}
void main() {
  float lean = sin(u_tick * 2.17) * 0.8 + sin(u_tick * 0.61) * 0.2;
  float tilt = cos(u_tick * 1.73) * 0.7 + cos(u_tick * 0.37) * 0.3;
  vec4 c = texture(u_in, v_uv);
  float r = texture(u_in, v_uv + vec2(u_split * lean, 0.0)).r;
  float b = texture(u_in, v_uv - vec2(u_split * tilt, 0.0)).b;
  vec2 drift = vec2(u_tick * 0.37, u_tick * 0.53);
  float blot = cloud(v_uv * vec2(20.0, 14.0) + drift) * 0.65 + cloud(v_uv * vec2(47.0, 33.0) - drift) * 0.35;
  float mark = smoothstep(0.58, 0.8, blot) * u_stain;
  color = vec4(vec3(r, c.g, b) * mix(vec3(1.0), vec3(1.0, 0.95, 0.15), mark), c.a);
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
  const wide = Math.min(Math.max((long - 1) / 0.8, 0), 1);
  const ease = wide * wide * (3 - 2 * wide);
  return (1 - size) * (2.1 + 0.7 * ease) + 1.4 - 0.7 * ease;
}

const FISHEYE = `uniform sampler2D u_in;
uniform float u_curl;
uniform float u_view;
uniform float u_scale;
void main() {
  vec2 p = (v_uv - 0.5) * u_view;
  float open = 1.0 - smoothstep(0.7, 0.712, length(p) * u_scale);
  vec2 aspect = u_size / max(u_size.x, u_size.y);
  vec2 d = p * aspect;
  float r = length(d);
  const float edge = 0.70710678;
  float pulled = edge * sinh(u_curl * min(r / edge, 1.0)) / sinh(u_curl);
  vec2 at = (r > 0.0 ? d / r * pulled : d) / aspect * u_scale + 0.5;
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
  const grade = tone(LENS_GRADE, lens.filter ?? 0);
  return (kit, input, frame) =>
    kit.pass(
      FISHEYE,
      { u_in: grade(kit, input, frame) },
      {
        u_curl: 0.3 + 3 * lens.distortion,
        u_view: 1 / (0.6 * lens.range + 0.7),
        u_scale: lensScale(kit.width / kit.height, lens.size),
      },
    );
}

const RASTER = `uniform sampler2D u_in;
uniform float u_lines;
uniform float u_grain;
float speckle(vec2 p) {
  return fract(sin(dot(p, vec2(12.71, 78.23))) * 24634.63);
}
void main() {
  float gap = v_uv.y - fract(u_time * 0.45);
  float kick = 0.006 * exp(-gap * gap * 900.0) * sin(v_uv.y * 120.0);
  vec4 c = texture(u_in, vec2(v_uv.x + kick, v_uv.y));
  float phase = v_uv.y * u_size.y * 3.14159265;
  vec3 rows = vec3(cos(phase), cos(phase + 2.094), cos(phase + 4.189));
  vec3 lit = c.rgb * (1.0 + rows * 0.3 * u_lines) * (1.0 - 0.18 * u_lines * (0.5 + 0.5 * cos(phase * 2.0)));
  vec2 grit = floor(v_uv * u_size / 3.0) + floor(u_time * 24.0) * vec2(7.0, 13.0);
  lit += c.a * (speckle(grit) - 0.3) * u_grain;
  color = vec4(clamp(lit, vec3(0.0), vec3(c.a)), c.a);
}`;

const BOWL = `uniform sampler2D u_in;
uniform float u_bow;
uniform float u_frame;
void main() {
  vec2 d = (v_uv - 0.5) * 2.0;
  vec2 at = d * (1.0 + u_bow * dot(d, d)) * 0.5 + 0.5;
  vec4 c = texture(u_in, at);
  if (any(lessThanEqual(at, vec2(0.0))) || any(greaterThanEqual(at, vec2(1.0)))) c = vec4(0.0);
  vec2 q = abs(d);
  float box = pow(pow(q.x, 6.0) + pow(q.y, 6.0), 1.0 / 6.0);
  color = vec4(c.rgb * (1.0 - smoothstep(0.78, 1.02, box) * u_frame), c.a);
}`;

export interface Screen {
  bend: number;
  frame: number;
  lines: number;
  grain?: number;
}

export function screen(set: Screen): FilmEffect {
  const bow = 1 / (3.8 - set.bend) ** 2;
  return (kit, input) => {
    const striped = kit.pass(RASTER, { u_in: input }, { u_lines: set.lines, u_grain: set.grain ?? 0.02 });
    return kit.pass(BOWL, { u_in: striped }, { u_bow: bow, u_frame: set.frame });
  };
}
