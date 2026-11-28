import type { FilmEffect, Layer } from "./fx";

const MOST_SIDE = 1024;
const RUN_LENGTH = 1.25;
const SLOPE = 0.35;
const TRAIL_SPEED: [number, number] = [0.25, 0.6];

function seeded(seed: number): () => number {
  let state = seed;
  return () => {
    state = (state + 1831565813) | 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
  };
}

const coin = seeded(7);
const normal = () => Math.sqrt(-2 * Math.log(1 - coin())) * Math.cos(2 * Math.PI * coin());
const BEADS = Array.from({ length: 230 }, () => ({
  x: coin(),
  y: coin(),
  radius: 0.0032 * Math.exp(normal() * 0.55),
  phase: coin(),
  period: 3 + coin() * 5,
}));
const RUNS = Array.from({ length: 48 }, () => ({
  x: coin(),
  y: coin() * RUN_LENGTH,
  tail: 0.015 + coin() * coin() * 0.115,
  width: 0.003 + coin() * 0.008,
  speed: TRAIL_SPEED[0] + coin() * (TRAIL_SPEED[1] - TRAIL_SPEED[0]),
}));

function paintWater(context: OffscreenCanvasRenderingContext2D, side: number, clock: number): void {
  context.fillStyle = "#000";
  context.fillRect(0, 0, side, side);
  for (const bead of BEADS) {
    const shown = Math.min(1, Math.max(0, Math.sin(Math.PI * ((clock / bead.period + bead.phase) % 1)) * 3));
    if (shown <= 0.05) continue;
    const level = Math.round(255 * shown);
    context.fillStyle = `rgb(${level},${level},${level})`;
    context.beginPath();
    context.arc(
      bead.x * side,
      ((bead.y + clock * 0.006) % 1) * side,
      bead.radius * side * (0.6 + 0.4 * shown),
      0,
      2 * Math.PI,
    );
    context.fill();
  }
  for (const run of RUNS) {
    const y = (((run.y + clock * run.speed) % RUN_LENGTH) - 0.1) * side;
    const x = run.x * side;
    const width = Math.max(run.width * side, 1);
    const tail = run.tail * side;
    for (let step = 0; step < 10; step++) {
      const along = step / 10;
      const level = Math.round(255 * (1 - along) ** 1.5);
      const half = (width * (1 - along * 0.75)) / 2;
      context.fillStyle = `rgb(${level},${level},${level})`;
      context.fillRect(x - half, y - tail * (along + 0.1), 2 * half, tail * 0.1 + 1);
    }
    context.fillStyle = "#fff";
    context.beginPath();
    context.ellipse(x, y, width * 0.75, width, 0, 0, 2 * Math.PI);
    context.fill();
  }
}

function paintPrints(side: number): OffscreenCanvas {
  const canvas = new OffscreenCanvas(side, side);
  const context = canvas.getContext("2d")!;
  const next = seeded(23);
  const image = context.createImageData(side, side);
  const smudges = Array.from({ length: 6 }, () => [next(), next(), 0.08 + next() * 0.2] as const);
  for (let row = 0; row < side; row++) {
    for (let column = 0; column < side; column++) {
      let weight = 0;
      for (const [x, y, size] of smudges)
        weight += Math.exp(-(((column / side - x) ** 2 + (row / side - y) ** 2) / (size * size)));
      const level =
        (0.05 + 0.018 * Math.min(weight, 1.5) + (next() - 0.5) * 0.05 * (0.6 + Math.min(weight, 1))) * 255;
      const at = (row * side + column) * 4;
      image.data[at] = level * 0.9;
      image.data[at + 1] = level * 1.02;
      image.data[at + 2] = level * 1.05;
      image.data[at + 3] = 255;
    }
  }
  context.putImageData(image, 0, 0);
  context.fillStyle = "rgba(210,215,215,0.9)";
  for (let index = 0; index < 260; index++) {
    context.globalAlpha = 0.15 + next() * 0.6;
    context.beginPath();
    context.arc(next() * side, next() * side, (0.4 + next() * next() * 2) * (side / 1024), 0, 2 * Math.PI);
    context.fill();
  }
  context.strokeStyle = "rgba(190,195,195,1)";
  context.lineWidth = side / 1024;
  for (let index = 0; index < 14; index++) {
    const x = next() * side;
    const y = next() * side;
    const turn = next() * Math.PI * 2;
    const length = (0.015 + next() * 0.05) * side;
    context.globalAlpha = 0.12 + next() * 0.3;
    context.beginPath();
    context.moveTo(x, y);
    context.quadraticCurveTo(
      x + Math.cos(turn) * length,
      y + Math.sin(turn) * length,
      x + Math.cos(turn + 0.8) * length * 1.6,
      y + Math.sin(turn + 0.8) * length * 1.6,
    );
    context.stroke();
  }
  context.globalAlpha = 1;
  return canvas;
}

const GLASS = `uniform sampler2D u_in;
uniform sampler2D u_inDrops;
uniform sampler2D u_behind;
uniform sampler2D u_water;
uniform sampler2D u_prints;
uniform float u_tile;
uniform float u_texture;
uniform float u_noise;
uniform float u_open;
uniform float u_slope;
uniform float u_reach;
vec2 mirrored(vec2 p) {
  return abs(mod(p - 1.0, 2.0) - 1.0);
}
vec2 corner(vec2 cell) {
  return fract(sin(vec2(dot(cell, vec2(127.1, 311.7)), dot(cell, vec2(269.5, 183.3)))) * 43758.5453) * 2.0 - 1.0;
}
float swell(vec2 p) {
  vec2 cell = floor(p);
  vec2 f = p - cell;
  vec2 w = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(dot(corner(cell), f), dot(corner(cell + vec2(1.0, 0.0)), f - vec2(1.0, 0.0)), w.x),
    mix(dot(corner(cell + vec2(0.0, 1.0)), f - vec2(0.0, 1.0)), dot(corner(cell + vec2(1.0)), f - vec2(1.0)), w.x),
    w.y
  );
}
void main() {
  vec2 q = mirrored((v_uv * u_size - u_size * 0.5) / u_tile + 0.5);
  float here = texture(u_water, q).r;
  vec4 refracted = vec4(0.0);
  if (here >= 0.02) {
    vec2 side = vec2(6.0 / 720.0) * min(u_size.x, u_size.y) / u_size;
    vec2 slope = vec2(
      texture(u_water, q - vec2(side.x, 0.0)).r - texture(u_water, q + vec2(side.x, 0.0)).r,
      texture(u_water, q - vec2(0.0, side.y)).r - texture(u_water, q + vec2(0.0, side.y)).r
    );
    float flatness = dot(slope, slope);
    slope = normalize(vec4(slope, sqrt(1.0 - clamp(flatness, 0.0, 1.0)), abs(slope.x + slope.y))).xy;
    vec2 way = vec2(0.0);
    float turn = 0.0;
    for (int i = 1; i < 40; i++) {
      turn += 0.157;
      vec2 step = vec2(cos(turn), sin(turn)) * float(i) * 0.0025;
      if (texture(u_water, q + step).r - here < -0.5) {
        way = step;
        break;
      }
    }
    vec2 bend = slope * u_slope + way * 16.0;
    vec2 fetch = vec2(bend.x, -bend.y) * 0.25 * here;
    fetch *= min(1.0, u_reach / max(length(fetch), 0.00001));
    refracted = texture(u_inDrops, mirrored(v_uv + fetch)) * here;
  }
  vec4 seen = refracted / max(here, 0.02);
  vec4 swum = texture(u_behind, v_uv - vec2((swell(v_uv * 20.0) + 0.5) * 0.02, -(swell(v_uv * 25.0) + 0.5) * 0.03) * here);
  vec3 rgb = mix(swum.rgb, seen.rgb, here * 0.67);
  float alpha = mix(swum.a, seen.a, here * 0.67);
  if (u_noise > 0.0) {
    float grain = fract(sin(dot(v_uv, vec2(12.9898, 78.233)) + u_time * 0.1) * 43758.5453);
    rgb = mix(rgb, 1.0 - (1.0 - rgb) * (1.0 - grain * alpha), 0.2 * u_noise);
  }
  if (u_texture > 0.0) {
    vec3 dust = texture(u_prints, v_uv).rgb * u_texture * alpha;
    rgb = 1.0 - (1.0 - rgb) * (1.0 - dust);
  }
  vec4 result = vec4(rgb, max(alpha, max(rgb.r, max(rgb.g, rgb.b))));
  float shortSide = min(u_size.x, u_size.y);
  float far = length((v_uv - 0.5) * u_size / shortSide);
  float open = smoothstep(0.0, 0.2, u_open * (max(u_size.x, u_size.y) / shortSide) - far);
  color = mix(texture(u_in, v_uv), result, open);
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

let prints: OffscreenCanvas | null = null;

export function rain(look: Rain): FilmEffect {
  const tile = 1 + 0.5 * (look.size ?? 0);
  const pace = 0.5 + 1.5 * (look.speed ?? 0);
  const name = `water-${tile}`;
  let canvas: OffscreenCanvas | null = null;
  let drawnAt = NaN;
  let water: Layer | null = null;
  let dust: Layer | null = null;
  return (kit, input, frame) => {
    const side = Math.min(MOST_SIDE, Math.ceil((Math.max(kit.width, kit.height) * tile) / 2));
    if (!canvas || canvas.width !== side) {
      canvas = new OffscreenCanvas(side, side);
      drawnAt = NaN;
    }
    const clock = frame.time * pace;
    if (drawnAt !== clock || !water) {
      paintWater(canvas.getContext("2d")!, side, clock);
      drawnAt = clock;
      water = kit.upload(name, canvas);
    }
    prints ??= paintPrints(1024);
    dust ??= kit.upload("water-prints", prints);
    const lit = (look.over ?? []).reduce((layer, effect) => effect(kit, layer, frame), input);
    const share = (amount: number, scale: number) => (amount * scale) / 1000 / 2.5;
    const drops = kit.blur(lit, share(look.intensity ?? 0, 100) * frame.unit);
    const behind = kit.blur(lit, share(look.blur ?? 0, 30) * frame.unit);
    return kit.pass(
      GLASS,
      { u_in: input, u_inDrops: drops, u_behind: behind, u_water: water, u_prints: dust },
      {
        u_tile: Math.max(kit.width, kit.height) * tile,
        u_texture: look.texture ?? 0,
        u_noise: look.noise ?? 0,
        u_open: 0.6 * (1 - (look.range ?? 0)) + 0.15,
        u_slope: SLOPE,
        u_reach: look.reach ?? 10,
      },
    );
  };
}
