import type { FilmEffect } from "./fx";

const CORNERS: [number, number][] = [
  [-1, -1],
  [-1, 1],
  [1, 1],
  [1, -1],
  [0, 0],
];
const ORDER = [0, 1, 2, 3, 4, 3, 2, 1, 0, 4];

const MOVE = `uniform sampler2D u_in;
uniform vec2 u_by;
void main() {
  color = texture(u_in, v_uv + u_by);
}`;

export function shaking(amount: number, rate: number): FilmEffect {
  return (kit, input, frame) => {
    const speed = 15 * rate + 15;
    const [x, y] = CORNERS[ORDER[Math.floor(frame.time * speed) % ORDER.length]!]!;
    return kit.pass(MOVE, { u_in: input }, { u_by: [x * 0.04 * amount, -y * 0.04 * amount] });
  };
}
