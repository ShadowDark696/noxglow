import type { FilmEffect } from "./fx";

const SPLIT = `uniform sampler2D u_in;
uniform vec2 u_by;
void main() {
  vec4 c = texture(u_in, v_uv);
  vec3 s = vec3(texture(u_in, v_uv + u_by * vec2(2.0, 2.0)).r, texture(u_in, v_uv + u_by * vec2(2.0, 0.0)).g, texture(u_in, v_uv + u_by * vec2(-2.0, 0.6)).b);
  color = vec4((s - c.rgb) * 0.5 + 0.5, 1.0);
}`;

const FRINGE = `uniform sampler2D u_in;
uniform sampler2D u_fringe;
void main() {
  vec4 c = texture(u_in, v_uv);
  color = vec4(clamp(c.rgb + (texture(u_fringe, v_uv).rgb - 0.5) * 2.0, vec3(0.0), vec3(c.a)), c.a);
}`;

const PUSH = `uniform sampler2D u_in;
uniform sampler2D u_wide;
uniform float u_amount;
void main() {
  vec4 c = texture(u_in, v_uv);
  vec3 pushed = c.rgb + (c.rgb - texture(u_wide, v_uv).rgb) * u_amount;
  color = vec4(clamp(pushed, vec3(0.0), vec3(c.a)), c.a);
}`;

const OVERLAY = `uniform sampler2D u_in;
uniform float u_amount;
uniform float u_seed;
uniform vec2 u_grid;
vec3 hash(vec2 p) {
  vec3 q = fract(p.xyx * vec3(0.1031, 0.103, 0.0973) + u_seed);
  q += dot(q, q.yzx + 33.33);
  return fract((q.xxy + q.yzz) * q.zyx);
}
void main() {
  vec4 c = texture(u_in, v_uv);
  if (c.a <= 0.0) { color = c; return; }
  vec3 n = hash(floor(v_uv * u_grid)) - 0.5;
  vec3 low = vec3(0.832, 0.376, 0.864);
  vec3 high = vec3(0.476, 0.258, 0.548);
  n = n * mix(low, high, step(0.0, n)) + 0.5;
  vec3 s = c.rgb / c.a;
  vec3 over = mix(2.0 * s * n, 1.0 - 2.0 * (1.0 - s) * (1.0 - n), step(0.5, s));
  color = vec4(mix(s, clamp(over, 0.0, 1.0), u_amount) * c.a, c.a);
}`;

const GRAIN = `uniform sampler2D u_in;
uniform float u_amount;
uniform float u_time_key;
void main() {
  vec4 c = texture(u_in, v_uv);
  float x = (v_uv.x + 4.0) * (v_uv.y + 224.0) * u_time_key;
  float grain = (mod((mod(x, 13.0) + 1.0) * (mod(x, 123.0) + 1.0), 0.01) - 0.005) * u_amount;
  color = vec4(clamp(c.rgb + grain * c.a, vec3(0.0), vec3(c.a)), c.a);
}`;

export function wornPrint(fringe: number, grit: number, rate: number): FilmEffect {
  return (kit, input, frame) => {
    const scale = frame.unit / 720;
    const reach = 1.2 * fringe;
    const split = kit.pass(
      SPLIT,
      { u_in: input },
      { u_by: [(0.6 * reach * scale) / kit.width, (0.6 * reach * scale) / kit.height] },
    );
    const fringed = kit.pass(FRINGE, { u_in: input, u_fringe: kit.blur(split, 3.9 * reach * scale) });
    const pushed = kit.pass(
      PUSH,
      { u_in: fringed, u_wide: kit.blur(fringed, 5 * scale) },
      { u_amount: 3.6 * fringe },
    );
    const step = Math.floor(frame.time * (3 + 27 * rate));
    return kit.pass(
      OVERLAY,
      { u_in: pushed },
      {
        u_amount: grit,
        u_seed: (step % 97) * 0.731,
        u_grid: [(kit.width / frame.unit) * 720, (kit.height / frame.unit) * 720],
      },
    );
  };
}

export function filmGrain(amount: number): FilmEffect {
  return (kit, input, frame) =>
    kit.pass(GRAIN, { u_in: input }, { u_amount: 40 * amount, u_time_key: (frame.time % 10) + 3 });
}
