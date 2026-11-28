import type { FilmEffect } from "./fx";

type Rgb = [number, number, number];

const BULGE = `uniform sampler2D u_in;
uniform float u_power;
void main() {
  vec2 fit = u_size / max(u_size.x, u_size.y);
  vec2 d = (v_uv - 0.5) * fit;
  float r = max(length(d), 0.00001);
  const float corner = 0.70710678;
  float reach = tan(r / corner * u_power) * corner / tan(u_power);
  vec2 bent = mix(d / r * reach, d, smoothstep(0.0, 2.3, r));
  color = texture(u_in, 0.5 + bent / fit);
}`;

export function bulge(distortion: number): FilmEffect {
  return (kit, input) => kit.pass(BULGE, { u_in: input }, { u_power: Math.PI * (0.35 * distortion + 0.1) });
}

const APERTURE = `uniform sampler2D u_in;
uniform float u_amount;
uniform vec3 u_tint;
vec3 overlay(vec3 a, vec3 b) {
  return mix(2.0 * a * b, 1.0 - 2.0 * (1.0 - a) * (1.0 - b), step(0.5, a));
}
void main() {
  vec4 c = texture(u_in, v_uv);
  if (c.a <= 0.001) {
    color = c;
    return;
  }
  vec3 plain = clamp(c.rgb / c.a, 0.0, 1.0);
  vec3 grid = u_tint * (1.0 + 0.1 * sin(v_uv.x * 6.2832 * 227.0) + 0.03 * sin(v_uv.y * 6.2832 * 111.0));
  color = vec4(mix(plain, overlay(plain, clamp(grid, 0.0, 1.0)), u_amount) * c.a, c.a);
}`;

export function aperture(amount: number, tint: Rgb = [0.53, 0.546, 0.6]): FilmEffect {
  return (kit, input) => kit.pass(APERTURE, { u_in: input }, { u_amount: amount, u_tint: tint });
}

export interface TearLook {
  tear: number;
  split: number;
  shift: number;
  rate?: number;
}

const PULLS = [1, 0, 1, -1, 0.9, 0.9, -1.1, 0.9, 0, -1.1, 0.9, 1, 1, -1.1];

const TEAR = `uniform sampler2D u_in;
uniform float u_step;
uniform float u_tear;
uniform float u_split;
uniform float u_shift;
float hash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
void main() {
  float row = floor(v_uv.y * 300.0);
  float along = fract(v_uv.y * 300.0);
  float jitter = mix(hash(vec2(row, u_step)) - 0.5, hash(vec2(row + 1.0, u_step)) - 0.5, smoothstep(0.2, 0.8, along));
  float band = 0.25 + 0.75 * smoothstep(0.2, 0.75, sin(v_uv.y * 12.0 + u_step * 0.09) * 0.5 + 0.5);
  float cell = floor(v_uv.x * 9.0 + hash(vec2(row, 7.0)) * 9.0);
  float streak = step(0.985, hash(vec2(row * 3.0 + cell * 17.0, u_step + 11.0)));
  float slip = u_tear * (jitter * band * 0.8 + streak);
  vec2 at = vec2(v_uv.x - u_shift + slip, v_uv.y);
  float pull = u_split * 4.0 * v_uv.x * (1.0 - v_uv.x);
  vec4 c = texture(u_in, at);
  vec4 r = texture(u_in, at + vec2(pull, 0.0));
  vec4 b = texture(u_in, at - vec2(pull, 0.0));
  color = vec4(r.r, c.g, b.b, (r.a + c.a + b.a) / 3.0);
}`;

export function torn(look: TearLook): FilmEffect {
  return (kit, input, frame) => {
    const pull = PULLS[Math.floor(frame.time * 6) % PULLS.length]!;
    return kit.pass(
      TEAR,
      { u_in: input },
      {
        u_step: Math.floor(frame.time * (look.rate ?? 15)),
        u_tear: look.tear,
        u_split: look.split * pull,
        u_shift: look.shift,
      },
    );
  };
}

export function soften(share: number): FilmEffect {
  return (kit, input, frame) => kit.blur(input, share * frame.unit);
}
