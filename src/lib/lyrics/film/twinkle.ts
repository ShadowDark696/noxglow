import type { FilmEffect } from "./fx";

const SEEDS = `uniform sampler2D u_in;
uniform float u_cells;
uniform float u_clock;
uniform float u_aspect;
vec3 hash(vec2 c) {
  return fract(sin(vec3(dot(c, vec2(127.1, 311.7)), dot(c, vec2(269.5, 183.3)), dot(c, vec2(419.2, 371.9)))) * 43758.5453);
}
void main() {
  vec2 grid = vec2(u_cells * max(u_aspect, 1.0), u_cells / min(u_aspect, 1.0));
  vec2 cell = floor(v_uv * grid);
  vec3 h = hash(cell);
  vec2 point = (cell + 0.15 + h.xy * 0.7) / grid;
  float phase = fract(u_clock + h.z);
  float flash = smoothstep(0.0, 0.08, phase) * smoothstep(0.32, 0.1, phase);
  vec4 here = texture(u_in, point);
  float bright = max(here.r, max(here.g, here.b));
  float dot_ = smoothstep(1.6, 0.4, length((v_uv - point) * u_size));
  color = vec4(vec3(dot_ * flash * smoothstep(0.45, 0.9, bright)), 1.0);
}`;

const RAYS = `uniform sampler2D u_seeds;
uniform float u_reach;
uniform float u_turn;
void main() {
  float sum = 0.0;
  for (int d = 0; d < 4; d++) {
    float a = u_turn + float(d) * 1.5707963;
    vec2 way = vec2(cos(a), sin(a)) / u_size;
    for (int i = 0; i < 28; i++) {
      float t = float(i) / 27.0;
      sum += texture(u_seeds, v_uv + way * t * u_reach).r * (1.0 - t) * (1.0 - t);
    }
  }
  color = vec4(vec3(min(sum * 0.5, 1.0)), 1.0);
}`;

const SCREEN = `uniform sampler2D u_in;
uniform sampler2D u_rays;
uniform float u_strength;
void main() {
  vec4 a = texture(u_in, v_uv);
  float ray = texture(u_rays, v_uv).r * u_strength;
  vec3 rgb = a.rgb + vec3(ray) - a.rgb * ray;
  color = vec4(rgb, a.a + ray - a.a * ray);
}`;

export interface Twinkle {
  size: number;
  number: number;
  rotate: number;
  strength?: number;
}

export function twinkles(look: Twinkle): FilmEffect {
  return (kit, input, frame) => {
    const cells = Math.round(4 + 30 * look.number);
    const seeds = kit.pass(
      SEEDS,
      { u_in: input },
      { u_cells: cells, u_clock: frame.time / 0.9, u_aspect: kit.width / kit.height },
    );
    const rays = kit.pass(
      RAYS,
      { u_seeds: seeds },
      { u_reach: (look.size * 0.25 * frame.unit) / 2, u_turn: Math.PI / 4 + frame.time * look.rotate },
    );
    return kit.pass(SCREEN, { u_in: input, u_rays: rays }, { u_strength: look.strength ?? 1 });
  };
}
