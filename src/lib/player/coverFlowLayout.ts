import { clamp } from "@/lib/time";

export interface FlowGeometry {
  half: number;
  cardPx: number;
  tilt: number;
}

const NEAR_RATIO = 0.84;
const FAR_RATIO = 0.4;

export function cardStyle(offsetFromCenter: number, geometry: FlowGeometry): string {
  const offset = clamp(offsetFromCenter, -geometry.half - 1, geometry.half + 1);
  const spread = Math.abs(offset);
  const side = Math.sign(offset);
  const near = NEAR_RATIO * geometry.cardPx;
  const far = FAR_RATIO * geometry.cardPx;
  const distance = spread <= 1 ? spread * near : near + (spread - 1) * far;
  const scale = 1 - Math.min(spread, 1) * 0.09 - Math.max(0, Math.min(spread, 2) - 1) * 0.08;
  const turn = Math.min(spread, 1) * 26 + Math.max(0, spread - 1) * 6;
  const rotate = -side * turn * (0.5 + geometry.tilt);
  const depth = -spread * 0.3 * geometry.cardPx;
  const opacity = spread > geometry.half + 0.5 ? 0 : 1 - Math.max(0, spread - geometry.half + 0.5);
  const layer = 100 - Math.round(spread * 10);
  return `transform: translateX(${side * distance}px) translateZ(${depth}px) rotateY(${rotate}deg) scale(${scale}); opacity: ${opacity}; z-index: ${layer};`;
}

export function albumSubtitle(year: number | null, kind: string): string {
  const label = kind === "ep" ? "EP" : kind.charAt(0).toUpperCase() + kind.slice(1);
  return year ? `${year} · ${label}` : label;
}
