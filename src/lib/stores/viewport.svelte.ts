export const REFERENCE_WIDTH = 1600;
export const REFERENCE_HEIGHT = 900;

export const viewport = $state({ unit: 1, player: 1, height: REFERENCE_HEIGHT });

function measure(): number {
  return Math.min(innerWidth / REFERENCE_WIDTH, innerHeight / REFERENCE_HEIGHT);
}

export function startViewport(): () => void {
  const apply = () => {
    viewport.unit = measure();
    viewport.height = innerHeight / viewport.unit;
    document.documentElement.style.setProperty("--u", `${viewport.unit}px`);
  };
  apply();
  addEventListener("resize", apply);
  return () => removeEventListener("resize", apply);
}

export function playerScale(size: number): number {
  return (0.8 + 0.45 * size) / (0.8 + 0.45 * 0.45);
}

export function scaled(value: number): number {
  return Math.max(1, Math.round(value * viewport.unit * viewport.player));
}
