import type { FilmEffect, Layer } from "./fx";

type Kind = "loops" | "zigzag" | "burst" | "ticks" | "hand";

interface Mark {
  kind: Kind;
  seed: number;
  from: number;
  grow: number;
  until: number;
  x: number;
  y: number;
  w: number;
  h: number;
  thin: number;
  thick: number;
  turn: number;
  text?: string[];
}

const SHEET = 720;
const CYCLE = 80;
const KINDS: Kind[] = ["loops", "zigzag", "burst", "ticks", "hand", "zigzag", "hand", "loops"];
const PHRASES = [
  ["aquí estuve", "otra vez"],
  ["no pares"],
  ["sube", "el volumen"],
  ["noche larga"],
  ["x siempre"],
  ["ya casi", "amanece"],
  ["cantalo", "fuerte"],
];

const hand = (px: number) => `${px}px Kalam`;

const noise = (value: number, salt = 0) => {
  const wave = Math.sin(value * 127.1 + salt * 311.7) * 43758.5453;
  return wave - Math.floor(wave);
};

const MARKS: Mark[] = Array.from({ length: 16 }, (_, at) => {
  const seed = at + 1;
  const kind = KINDS[at % KINDS.length]!;
  const from = Math.floor(noise(seed, 3) * 50);
  const wide = kind === "hand" ? 0.22 + noise(seed, 4) * 0.12 : 0.2 + noise(seed, 4) * 0.45;
  const tall = kind === "hand" ? 0.08 + noise(seed, 5) * 0.06 : 0.08 + noise(seed, 5) * 0.2;
  return {
    kind,
    seed,
    from,
    grow: 3 + Math.floor(noise(seed, 6) * 4),
    until: Math.min(from + 12 + Math.floor(noise(seed, 7) * 30), CYCLE),
    x: noise(seed, 8) * (1 - wide),
    y: noise(seed, 9) * (1 - tall),
    w: wide,
    h: tall,
    thin: 1.2 + noise(seed, 10) * 0.8,
    thick: 5 + noise(seed, 11) * 5,
    turn: (noise(seed, 12) - 0.5) * 0.3,
    text: kind === "hand" ? PHRASES[at % PHRASES.length] : undefined,
  };
});

const WALL = `uniform sampler2D u_in;
uniform sampler2D u_wall;
uniform float u_strength;
uniform float u_dust;
uniform float u_noise;
float hash(vec3 p) {
  p = fract(p * 0.1031);
  p += dot(p, p.yzx + 33.33);
  return fract((p.x + p.y) * p.z);
}
void main() {
  vec4 a = texture(u_in, v_uv);
  vec2 uv = (gl_FragCoord.xy - 0.5 * u_size) / max(u_size.x, u_size.y) + 0.5;
  float mark = texture(u_wall, uv).a;
  float light = mark * u_strength;
  vec4 c = vec4(a.rgb * (1.0 - light) + vec3(light), a.a + light - a.a * light);
  vec2 at = floor(gl_FragCoord.xy);
  float luma = dot(c.rgb, vec3(0.299, 0.587, 0.114));
  float n = (hash(vec3(at, 1.0)) - 0.5) * 15.0 + (hash(vec3(at, 2.0)) - 0.5) * 35.0 * (1.0 - luma);
  c.rgb = clamp(c.rgb + n / 255.0 * u_noise / 0.3, vec3(0.0), vec3(c.a));
  vec2 cell = floor(gl_FragCoord.xy * 500.0 / min(u_size.x, u_size.y));
  float dust = 0.02 * (0.3 + 1.4 * hash(vec3(cell, u_dust * 7.0 + 1.0)));
  color = vec4(c.rgb * (1.0 - dust) + vec3(dust), c.a + dust - c.a * dust);
}`;

type Point = [number, number];

function trace(context: OffscreenCanvasRenderingContext2D, points: Point[], share: number): void {
  const count = Math.max(2, Math.floor(points.length * share));
  context.beginPath();
  for (let at = 0; at < count; at++) context.lineTo(points[at]![0], points[at]![1]);
  context.stroke();
}

function loops(mark: Mark): Point[] {
  const points: Point[] = [];
  const turns = 6 + Math.floor(noise(mark.seed, 1) * 4);
  for (let step = 0; step < 240; step++) {
    const along = step / 240;
    const angle = along * turns * Math.PI * 2;
    const swell = 0.5 + 0.5 * Math.sin(along * 9 + mark.seed);
    const x =
      mark.x +
      mark.w *
        (along * 0.8 + 0.1 + 0.16 * Math.sin(angle) * (0.5 + noise(mark.seed, Math.floor(along * turns))));
    const y = mark.y + mark.h * (0.5 + 0.48 * Math.cos(angle + 0.8) * (0.55 + 0.45 * swell));
    points.push([x * SHEET, y * SHEET]);
  }
  return points;
}

function zigzag(mark: Mark): Point[] {
  const points: Point[] = [];
  const upright = mark.h > mark.w;
  let along = 0;
  for (let step = 0; step <= 34; step++) {
    along = Math.min(along + (0.3 + 1.7 * noise(mark.seed, step + 40)) / 34, 1);
    const side = step % 2 ? 0.5 + 0.5 * noise(mark.seed, step) : 0.5 - 0.5 * noise(mark.seed, step + 70);
    const x = upright ? mark.x + mark.w * side : mark.x + mark.w * along;
    const y = upright ? mark.y + mark.h * along : mark.y + mark.h * (side + mark.turn * (along - 0.5) * 8);
    points.push([x * SHEET, y * SHEET]);
  }
  return points;
}

function burst(mark: Mark): Point[] {
  const points: Point[] = [];
  const x = mark.x + mark.w / 2;
  const y = mark.y + mark.h / 2;
  for (let step = 0; step < 44; step++) {
    const angle = noise(mark.seed, step) * Math.PI * 2;
    const reach = (0.25 + 0.75 * noise(mark.seed, step + 100)) / 2;
    points.push([
      (x + Math.cos(angle) * reach * mark.w) * SHEET,
      (y + Math.sin(angle) * reach * mark.h * 0.7) * SHEET,
    ]);
    points.push([
      (x - Math.cos(angle) * reach * mark.w * 0.4) * SHEET,
      (y - Math.sin(angle) * reach * mark.h * 0.4) * SHEET,
    ]);
  }
  return points;
}

function ticks(context: OffscreenCanvasRenderingContext2D, mark: Mark, share: number): void {
  for (let row = 0; row < 2; row++) {
    for (let tick = 0; tick < 5; tick++) {
      if (tick / 5 > share) continue;
      const x = (mark.x + (mark.w * tick) / 5 + row * 0.01) * SHEET;
      const y = (mark.y + (row * mark.h) / 2) * SHEET;
      context.beginPath();
      context.moveTo(x, y);
      context.lineTo(x + 2, y + (mark.h / 2.6) * SHEET);
      context.stroke();
    }
    context.beginPath();
    context.moveTo((mark.x - 0.01) * SHEET, (mark.y + ((row + 0.4) * mark.h) / 2) * SHEET);
    context.lineTo((mark.x + mark.w) * SHEET, (mark.y + ((row + 0.1) * mark.h) / 2) * SHEET);
    context.stroke();
  }
}

function writing(context: OffscreenCanvasRenderingContext2D, mark: Mark, share: number): void {
  const lines = mark.text!;
  const px = ((mark.h / lines.length) * SHEET) / 1.05;
  context.save();
  context.translate(mark.x * SHEET, mark.y * SHEET);
  context.rotate(mark.turn);
  context.font = hand(px);
  context.textBaseline = "top";
  const stroke = context.lineWidth;
  lines.forEach((line, at) => {
    const shown = line.slice(0, Math.ceil(line.length * share));
    const squeeze = Math.min((mark.w * SHEET) / Math.max(context.measureText(line).width, 1), 1.2);
    context.lineWidth = stroke;
    context.save();
    context.translate(0, at * px * 1.05);
    context.scale(squeeze, 1);
    context.fillText(shown, 0, 0);
    if (stroke > 0) context.strokeText(shown, 0, 0);
    context.restore();
  });
  context.restore();
}

function drawMark(context: OffscreenCanvasRenderingContext2D, mark: Mark, step: number): void {
  const share = Math.min((step - mark.from + 1) / mark.grow, 1);
  const thicken = Math.min(Math.max((step - mark.from - mark.grow) / 4, 0), 1);
  context.save();
  context.translate((noise(mark.seed, step) - 0.5) * 4, (noise(mark.seed + 50, step) - 0.5) * 4);
  context.lineWidth = mark.thin + (mark.thick - mark.thin) * thicken;
  context.strokeStyle = "#fff";
  context.fillStyle = "#fff";
  context.lineJoin = "round";
  context.lineCap = "round";
  if (mark.kind === "loops") trace(context, loops(mark), share);
  if (mark.kind === "zigzag") trace(context, zigzag(mark), share);
  if (mark.kind === "burst") trace(context, burst(mark), share);
  if (mark.kind === "ticks") ticks(context, mark, share);
  if (mark.kind === "hand") writing(context, mark, share);
  context.restore();
}

export interface Scrawl {
  intensity: number;
  filter: number;
  speed: number;
}

export function scrawledWall(look: Scrawl): FilmEffect {
  const sheet = new OffscreenCanvas(SHEET, SHEET);
  const context = sheet.getContext("2d");
  let drawn = -1;
  let layer: Layer | null = null;
  return (kit, input, frame) => {
    if (!context) return input;
    const step = Math.floor(frame.time * (0.25 + 1.25 * look.speed) * 30) % CYCLE;
    const dust = Math.floor(frame.time * (0.5 + 1.5 * look.speed) * 30) % 4;
    if (drawn !== step || !layer) {
      context.clearRect(0, 0, SHEET, SHEET);
      for (const mark of MARKS) if (step >= mark.from && step < mark.until) drawMark(context, mark, step);
      layer = kit.upload("wall-scrawl", sheet);
      drawn = step;
    }
    return kit.pass(
      WALL,
      { u_in: input, u_wall: layer },
      { u_strength: look.intensity, u_dust: dust, u_noise: look.filter },
    );
  };
}
