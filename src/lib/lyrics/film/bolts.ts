import type { FilmEffect, Layer } from "./fx";

const SIZES: [number, number][] = [
  [0, 0.028],
  [0.25, 0.038],
  [0.5, 0.06],
  [0.75, 0.105],
  [0.9, 0.122],
  [1, 0.14],
];

const BOLT: [number, number][] = [
  [0.1, -0.5],
  [-0.2, 0.06],
  [-0.03, 0.06],
  [-0.11, 0.5],
  [0.21, -0.1],
  [0.03, -0.1],
];

const OVER = `uniform sampler2D u_in;
uniform sampler2D u_top;
void main() {
  vec4 a = texture(u_in, v_uv);
  vec4 b = texture(u_top, v_uv);
  color = b + a * (1.0 - b.a);
}`;

export function dice(seed: number): () => number {
  let state = seed | 0;
  return () => {
    state = (state + 1831565813) | 0;
    let mix = Math.imul(state ^ (state >>> 15), 1 | state);
    mix = (mix + Math.imul(mix ^ (mix >>> 7), 61 | mix)) ^ mix;
    return ((mix ^ (mix >>> 14)) >>> 0) / 4294967296;
  };
}

function sizeAt(coin: number): number {
  for (let at = 1; at < SIZES.length; at++) {
    if (coin > SIZES[at]![0]) continue;
    const [from, low] = SIZES[at - 1]!;
    const [to, high] = SIZES[at]!;
    return low + ((high - low) * (coin - from)) / (to - from);
  }
  return SIZES[SIZES.length - 1]![1];
}

function scatterBolts(
  context: OffscreenCanvasRenderingContext2D,
  width: number,
  height: number,
  step: number,
  main: string,
  pale: string,
): void {
  const short = Math.min(width, height);
  const coin = dice(step * 7919 + 13);
  const count = Math.round((14 * Math.max(width, height)) / short);
  for (let at = 0; at < count; at++) {
    const x = (coin() * 1.06 - 0.03) * width;
    const y = (coin() * 1.06 - 0.03) * height;
    const size = sizeAt(coin()) * short;
    const light = coin() < 0.3;
    const turn = (coin() - 0.5) * 0.9 + (coin() < 0.12 ? (coin() < 0.5 ? 1 : -1) * 0.9 : 0);
    const flip = coin() < 0.25 ? -1 : 1;
    context.save();
    context.translate(x, y);
    context.rotate(turn);
    context.scale(flip * size * 1.25, size);
    context.fillStyle = light ? pale : main;
    context.beginPath();
    BOLT.forEach(([px, py], place) => (place ? context.lineTo(px, py) : context.moveTo(px, py)));
    context.closePath();
    context.fill();
    context.restore();
  }
}

function scribble(
  context: OffscreenCanvasRenderingContext2D,
  width: number,
  height: number,
  step: number,
): void {
  const short = Math.min(width, height);
  const coin = dice(step * 104729 + 5);
  const count = Math.round((110 * Math.max(width, height)) / short);
  context.lineCap = "round";
  context.lineWidth = Math.max(short / 1000, 0.6);
  for (let at = 0; at < count; at++) {
    const x = coin() * width;
    const y = coin() * height;
    const reach = (0.004 + coin() * coin() * 0.03) * short;
    const angle = coin() * Math.PI * 2;
    const bend = (coin() - 0.5) * 1.6;
    context.strokeStyle = `rgba(235,235,235,${0.12 + coin() * coin() * 0.5})`;
    context.beginPath();
    context.moveTo(x, y);
    context.quadraticCurveTo(
      x + Math.cos(angle) * reach,
      y + Math.sin(angle) * reach,
      x + Math.cos(angle + bend) * reach * 1.7,
      y + Math.sin(angle + bend) * reach * 1.7,
    );
    context.stroke();
  }
}

export function boltStorm(speed: number, main: string, pale: string): FilmEffect {
  let canvas: OffscreenCanvas | null = null;
  let context: OffscreenCanvasRenderingContext2D | null = null;
  let key = "";
  let layer: Layer | null = null;
  return (kit, input, frame) => {
    if (!canvas || canvas.width !== kit.width || canvas.height !== kit.height) {
      canvas = new OffscreenCanvas(kit.width, kit.height);
      context = canvas.getContext("2d");
      layer = null;
    }
    if (!context) return input;
    const rate = speed / 0.68;
    const bolts = Math.floor((frame.time * rate) / 0.278 + 1e-6);
    const lines = Math.floor((frame.time * rate) / 0.233 + 1e-6);
    const next = `${bolts}:${lines}`;
    if (key !== next || !layer) {
      context.clearRect(0, 0, kit.width, kit.height);
      scribble(context, kit.width, kit.height, lines);
      scatterBolts(context, kit.width, kit.height, bolts, main, pale);
      key = next;
      layer = kit.upload("bolt-storm", canvas);
    }
    return kit.pass(OVER, { u_in: input, u_top: layer });
  };
}

export function steppedTime(effect: FilmEffect, step: number, offset: number): FilmEffect {
  return (kit, input, frame) =>
    effect(kit, input, {
      ...frame,
      time: Math.floor((frame.time - offset) / step + 1e-4) * step + offset + 0.001,
    });
}
