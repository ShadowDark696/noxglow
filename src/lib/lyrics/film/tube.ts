import type { FilmEffect } from "./fx";

type Rgb = [number, number, number];

const BULGE = `uniform sampler2D u_in;
uniform float u_centre;
void main() {
  vec2 aspect = u_size / max(u_size.x, u_size.y);
  vec2 offset = (v_uv - 0.5) * aspect;
  float reach = dot(offset, offset) / dot(aspect * 0.5, aspect * 0.5);
  float scale = mix(u_centre, 1.0, smoothstep(0.0, 1.0, sqrt(reach)));
  color = texture(u_in, 0.5 + offset * scale / aspect);
}`;

export function bulge(distortion: number): FilmEffect {
  const centre = 1 / (1 + 1.6 * Math.max(distortion, 0));
  return (kit, input) => kit.pass(BULGE, { u_in: input }, { u_centre: centre });
}

const APERTURE = `uniform sampler2D u_in;
uniform float u_amount;
uniform vec3 u_tint;
void main() {
  vec4 c = texture(u_in, v_uv);
  if (c.a <= 0.001) {
    color = c;
    return;
  }
  vec3 plain = clamp(c.rgb / c.a, 0.0, 1.0);
  float column = mod(floor(v_uv.x * u_size.x), 3.0);
  vec3 triad = vec3(column == 0.0, column == 1.0, column == 2.0);
  vec3 mask = mix(vec3(0.82), vec3(1.12), triad);
  float scan = 0.94 + 0.06 * cos(v_uv.y * u_size.y * 3.14159265);
  vec3 graded = clamp(plain * (u_tint / 0.56) * mask * scan, 0.0, 1.0);
  color = vec4(mix(plain, graded, u_amount) * c.a, c.a);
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

const TEAR = `uniform sampler2D u_in;
uniform float u_step;
uniform float u_tear;
uniform float u_split;
uniform float u_shift;
float lump(float x) {
  float cell = floor(x);
  float a = fract(sin(cell * 91.7) * 47453.3);
  float b = fract(sin((cell + 1.0) * 91.7) * 47453.3);
  float f = fract(x);
  return mix(a, b, f * f * (3.0 - 2.0 * f));
}
void main() {
  float y = v_uv.y;
  float wobble = lump(y * 160.0 + u_step * 13.0) - 0.5;
  float swell = smoothstep(0.35, 0.9, lump(y * 7.0 - u_step * 0.21));
  float snag = step(0.97, lump(floor(y * 90.0) * 3.7 + u_step * 5.3));
  float slip = u_tear * (wobble * 0.9 * (0.3 + 0.7 * swell) + snag * 0.9);
  vec2 at = vec2(v_uv.x - u_shift + slip, y);
  float spread = u_split * sin(v_uv.x * 3.14159265);
  vec4 mid = texture(u_in, at);
  vec4 warm = texture(u_in, at + vec2(spread, 0.0));
  vec4 cool = texture(u_in, at - vec2(spread, 0.0));
  color = vec4(warm.r, mid.g, cool.b, max(mid.a, (warm.a + cool.a) * 0.5));
}`;

export function torn(look: TearLook): FilmEffect {
  return (kit, input, frame) => {
    const beat = Math.floor(frame.time * 6);
    return kit.pass(
      TEAR,
      { u_in: input },
      {
        u_step: Math.floor(frame.time * (look.rate ?? 15)),
        u_tear: look.tear,
        u_split: look.split * Math.cos(beat * 2.399) * 1.05,
        u_shift: look.shift,
      },
    );
  };
}

export function soften(share: number): FilmEffect {
  return (kit, input, frame) => kit.blur(input, share * frame.unit);
}
