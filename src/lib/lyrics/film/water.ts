import type { FilmEffect } from "./fx";

const GLASS = `uniform sampler2D u_in;
uniform sampler2D u_inDrops;
uniform sampler2D u_behind;
uniform float u_tile;
uniform float u_texture;
uniform float u_noise;
uniform float u_open;
uniform float u_reach;
uniform float u_clock;
float roll(vec2 p) {
  return fract(sin(dot(p, vec2(63.71, 157.13))) * 41893.17);
}
vec2 mirrored(vec2 p) {
  return 1.0 - abs(1.0 - mod(p, 2.0));
}
float cloud(vec2 p) {
  vec2 i = floor(p);
  vec2 f = smoothstep(0.0, 1.0, fract(p));
  float a = mix(roll(i), roll(i + vec2(1.0, 0.0)), f.x);
  float b = mix(roll(i + vec2(0.0, 1.0)), roll(i + vec2(1.0, 1.0)), f.x);
  return mix(a, b, f.y);
}
vec3 dome(vec2 off) {
  float d2 = dot(off, off);
  return d2 < 1.0 ? vec3(off, sqrt(1.0 - d2)) : vec3(0.0);
}
vec3 beads(vec2 p, float t) {
  const float cells = 26.0;
  vec2 g = p * cells;
  vec2 home = floor(g);
  vec3 best = vec3(0.0);
  for (int j = -1; j <= 1; j++) {
    for (int i = -1; i <= 1; i++) {
      vec2 c = home + vec2(float(i), float(j));
      vec2 spot = c + 0.2 + 0.6 * vec2(roll(c), roll(c + 17.31));
      float radius = 0.12 + 0.34 * roll(c + 5.1) * roll(c + 9.7);
      float life = fract(t * (0.12 + 0.1 * roll(c + 2.2)) + roll(c + 7.7));
      float alive = smoothstep(0.0, 0.12, life) * (1.0 - smoothstep(0.7, 1.0, life));
      vec3 drop = dome((g - spot) / (radius * (0.6 + 0.4 * alive)));
      drop.z *= alive;
      if (drop.z > best.z) best = drop;
    }
  }
  return best;
}
vec3 runners(vec2 p, float t) {
  const float lanes = 12.0;
  float lane = floor(p.x * lanes);
  float seed = roll(vec2(lane, 3.3));
  float width = (0.006 + 0.008 * roll(vec2(lane, 4.4)));
  float x = (lane + 0.5 + (seed - 0.5) * 0.5) / lanes + sin(p.y * 30.0 + seed * 6.0) * 0.004;
  float fall = 0.25 + 0.35 * roll(vec2(lane, 8.1));
  float head = 0.7 - fract(t * fall / 1.4 + seed) * 1.4;
  vec3 best = dome(vec2(p.x - x, p.y - head) / vec2(width, width * 1.3));
  float tail = 0.04 + 0.12 * roll(vec2(lane, 6.6));
  float behind = p.y - head;
  if (behind > 0.0 && behind < tail) {
    const float gap = 0.018;
    float centre = head + (floor(behind / gap) + 0.5) * gap;
    float shrink = 0.45 * (1.0 - behind / tail);
    vec3 bead = dome(vec2(p.x - x, p.y - centre) / (width * max(shrink, 0.05)));
    bead.z *= step(0.35, roll(vec2(lane, floor(behind / gap))));
    if (bead.z > best.z) best = bead;
  }
  return best;
}
void main() {
  vec2 p = (v_uv - 0.5) * u_size / u_tile;
  vec3 a = beads(p + vec2(0.0, u_clock * 0.004), u_clock);
  vec3 b = runners(p, u_clock);
  vec3 wet = a.z > b.z ? a : b;
  vec4 result = texture(u_behind, v_uv);
  if (wet.z > 0.0) {
    vec2 fetch = -wet.xy * 0.035 * (1.0 - 0.5 * wet.z);
    fetch *= min(1.0, u_reach / max(length(fetch), 0.00001));
    vec4 seen = texture(u_inDrops, mirrored(v_uv + fetch));
    result = mix(result, seen, smoothstep(0.0, 0.25, wet.z) * 0.85);
  }
  float alpha = result.a;
  vec3 rgb = result.rgb;
  if (u_noise > 0.0) {
    float grain = roll(v_uv * u_size + floor(u_time * 24.0));
    rgb = mix(rgb, 1.0 - (1.0 - rgb) * (1.0 - grain * alpha), 0.2 * u_noise);
  }
  if (u_texture > 0.0) {
    vec2 px = v_uv * u_size;
    float smudge = 0.05 + 0.02 * cloud(px / 180.0) + (roll(floor(px)) - 0.5) * 0.04;
    float speck = step(0.9975, roll(floor(px / 2.0) + 4.0)) * 0.7;
    vec3 dust = vec3(smudge + speck) * vec3(0.92, 1.0, 1.04) * u_texture * alpha;
    rgb = 1.0 - (1.0 - rgb) * (1.0 - dust);
  }
  vec4 glass = vec4(rgb, max(alpha, max(rgb.r, max(rgb.g, rgb.b))));
  float shortSide = min(u_size.x, u_size.y);
  float far = length((v_uv - 0.5) * u_size / shortSide);
  float open = smoothstep(0.0, 0.2, u_open * (max(u_size.x, u_size.y) / shortSide) - far);
  color = mix(texture(u_in, v_uv), glass, open);
}`;

export interface Rain {
  size?: number;
  speed?: number;
  texture?: number;
  noise?: number;
  intensity?: number;
  blur?: number;
  range?: number;
  reach?: number;
  over?: FilmEffect[];
}

export function rain(look: Rain): FilmEffect {
  const tile = 1 + 0.5 * (look.size ?? 0);
  const pace = 0.5 + 1.5 * (look.speed ?? 0);
  return (kit, input, frame) => {
    const lit = (look.over ?? []).reduce((layer, effect) => effect(kit, layer, frame), input);
    const drops = kit.blur(lit, (look.intensity ?? 0) * 0.04 * frame.unit);
    const behind = kit.blur(lit, (look.blur ?? 0) * 0.012 * frame.unit);
    return kit.pass(
      GLASS,
      { u_in: input, u_inDrops: drops, u_behind: behind },
      {
        u_tile: Math.max(kit.width, kit.height) * tile,
        u_texture: look.texture ?? 0,
        u_noise: look.noise ?? 0,
        u_open: 0.6 * (1 - (look.range ?? 0)) + 0.15,
        u_reach: look.reach ?? 10,
        u_clock: frame.time * pace,
      },
    );
  };
}
