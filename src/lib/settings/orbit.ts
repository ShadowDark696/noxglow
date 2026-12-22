export const ROW = 34;
export const BREAK = 16;
export const BEND = 18;

const SAMPLES = 64;

export interface Stop {
  y: number;
  x: number;
  travelled: number;
}

export function bendAt(y: number, height: number): number {
  return BEND * (1 - (2 * y) / height) ** 2;
}

export function orbitPath(height: number): string {
  return `M ${BEND} 0 Q ${-BEND} ${height / 2} ${BEND} ${height}`;
}

function lengthTo(y: number, height: number): number {
  let length = 0;
  for (let index = 0; index < SAMPLES; index++) {
    const from = (y * index) / SAMPLES;
    const to = (y * (index + 1)) / SAMPLES;
    length += Math.hypot(to - from, bendAt(to, height) - bendAt(from, height));
  }
  return length;
}

export function layOut(blocks: number[]): { height: number; stops: Stop[] } {
  let y = 0;
  const centers = blocks.map((block, index) => {
    if (index > 0 && block !== blocks[index - 1]) y += BREAK;
    y += ROW;
    return y - ROW / 2;
  });
  const height = Math.max(ROW, y);
  const whole = lengthTo(height, height);
  return {
    height,
    stops: centers.map((center) => ({
      y: center,
      x: bendAt(center, height),
      travelled: (lengthTo(center, height) / whole) * 100,
    })),
  };
}
