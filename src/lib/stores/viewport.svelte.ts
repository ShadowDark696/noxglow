export const REFERENCE_WIDTH = 1600;
export const REFERENCE_HEIGHT = 900;

export const viewport = $state({ unit: 1 });

function measure(): number {
  return Math.min(innerWidth / REFERENCE_WIDTH, innerHeight / REFERENCE_HEIGHT);
}

export function startViewport(): () => void {
  const apply = () => {
    viewport.unit = measure();
    document.documentElement.style.setProperty("--u", `${viewport.unit}px`);
  };
  apply();
  addEventListener("resize", apply);
  return () => removeEventListener("resize", apply);
}

export function scaled(value: number): number {
  return Math.max(1, Math.round(value * viewport.unit));
}
