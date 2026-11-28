import type { FilmEffect } from "./fx";

const CYCLE = 194;

const FLICKERS: [number, number, number][] = [
  [-2, 3, 8],
  [14, 4, 8],
  [30, 3, 6],
  [37, 1, 1],
  [40, 1, 2],
  [45, 2, 3],
  [47, 3, 8],
  [62, 4, 9],
  [78, 2, 3],
  [82, 1, 1],
  [84, 1, 2],
  [88, 1, 2],
  [93, 4, 9],
  [110, 5, 10],
  [126, 5, 6],
  [133, 2, 5],
  [143, 2, 3],
  [147, 1, 1],
  [150, 1, 1],
  [153, 1, 1],
  [158, 4, 9],
  [173, 3, 2],
  [178, 2, 7],
  [190, 2, 8],
];

const GRAIN = `uniform sampler2D u_in;
uniform float u_grain;
float hash(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
  return 0.5 * noise(p) + 0.27 * noise(p * 2.13 + 7.1) + 0.15 * noise(p * 4.31 + 3.7) + 0.08 * noise(p * 8.7 + 1.3);
}
void main() {
  vec4 c = texture(u_in, v_uv);
  if (c.a < 0.003) {
    color = c;
    return;
  }
  vec3 rgb = c.rgb / c.a;
  float deep = clamp((max(rgb.r, max(rgb.g, rgb.b)) - min(rgb.r, min(rgb.g, rgb.b))) * 1.2, 0.0, 1.0);
  vec2 p = v_uv * u_size / u_grain;
  float grain = fbm(p / 11.0);
  float cut = mix(0.235, 0.295, deep);
  color = c * smoothstep(cut - 0.015, cut + 0.015, grain);
}`;

const LIGHT = `uniform sampler2D u_in;
uniform sampler2D u_near;
uniform sampler2D u_wide;
uniform float u_light;
uniform float u_strength;
void main() {
  vec4 a = texture(u_in, v_uv);
  vec4 n = texture(u_near, v_uv) * 1.5 * u_light * u_strength;
  vec4 w = texture(u_wide, v_uv) * 1.2 * u_light * u_strength;
  vec4 b = min(n + w, vec4(1.0));
  color = a + b - a * b;
}`;

export function flicker(time: number, rate: number): number {
  const at = (((time * 30 * (rate / 0.2)) % CYCLE) + CYCLE) % CYCLE;
  let light = 0;
  for (const [start, rise, fall] of FLICKERS) {
    const into = at - start;
    if (into < 0 || into > rise + fall) continue;
    light = Math.max(light, into < rise ? into / rise : 1 - (into - rise) / fall);
  }
  return light;
}

export function stageLight(rate: number, strength: number): FilmEffect {
  return (kit, input, frame) => {
    const worn = kit.pass(GRAIN, { u_in: input }, { u_grain: frame.unit / 512 });
    const light = flicker(frame.time, rate);
    if (light <= 0.01) return worn;
    const near = kit.blur(worn, 0.011 * frame.unit);
    const wide = kit.blur(worn, 0.03 * frame.unit);
    return kit.pass(
      LIGHT,
      { u_in: worn, u_near: near, u_wide: wide },
      { u_light: light, u_strength: strength / 0.07 },
    );
  };
}
