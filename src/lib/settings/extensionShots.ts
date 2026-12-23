import type { BridgeBrowser } from "@shared/contract";

export type GuideStep = "page" | "dev" | "load" | "folder";

export type Mark = [left: number, top: number, width: number, height: number];

export interface Shot {
  src: string;
  width: number;
  height: number;
  marks: Mark[];
}

export const GUIDE_STEPS: GuideStep[] = ["page", "dev", "load", "folder"];

const files = import.meta.glob<string>("../../assets/extension/*.webp", {
  eager: true,
  query: "?url",
  import: "default",
});

const sources = Object.fromEntries(
  Object.entries(files).map(([path, url]) => [path.slice(path.lastIndexOf("/") + 1, -".webp".length), url]),
);

const layouts: Record<string, Omit<Shot, "src">> = {
  "chrome-page-es": { width: 1100, height: 387, marks: [[18.01, 18.33, 69.11, 15.83]] },
  "chrome-page-en": { width: 1100, height: 387, marks: [[18.01, 18.33, 69.11, 15.83]] },
  "chrome-dev-es": { width: 1100, height: 387, marks: [[73.57, 41.25, 25.48, 13.75]] },
  "chrome-dev-en": { width: 1100, height: 387, marks: [[76.5, 41.25, 22.55, 13.75]] },
  "chrome-load-es": { width: 1100, height: 459, marks: [[3.51, 52.63, 25.46, 14.74]] },
  "chrome-load-en": { width: 1100, height: 459, marks: [[3.51, 52.63, 18.92, 14.74]] },
  "edge-page-es": { width: 1100, height: 416, marks: [[10.56, 15.59, 87.78, 13.24]] },
  "edge-page-en": { width: 1100, height: 416, marks: [[10.56, 15.59, 87.78, 13.24]] },
  "edge-dev-es": { width: 1100, height: 632, marks: [[4.67, 83.91, 29.83, 6.23]] },
  "edge-dev-en": { width: 1100, height: 632, marks: [[4.67, 83.91, 29.83, 6.23]] },
  "edge-load-es": { width: 1100, height: 452, marks: [[27.27, 44.18, 28.2, 13.76]] },
  "edge-load-en": { width: 1100, height: 452, marks: [[43.47, 44.18, 20.24, 13.76]] },
  "brave-page-es": { width: 1100, height: 387, marks: [[19.62, 17.5, 69.55, 15.0]] },
  "brave-page-en": { width: 1100, height: 387, marks: [[19.62, 17.5, 69.55, 15.0]] },
  "brave-dev-es": { width: 1100, height: 387, marks: [[70.64, 38.75, 28.18, 13.75]] },
  "brave-dev-en": { width: 1100, height: 387, marks: [[73.57, 38.75, 25.26, 13.75]] },
  "brave-load-es": { width: 1100, height: 459, marks: [[3.51, 50.53, 23.95, 14.74]] },
  "brave-load-en": { width: 1100, height: 459, marks: [[3.51, 50.53, 17.92, 14.74]] },
  "folder-es": {
    width: 1100,
    height: 340,
    marks: [
      [18.18, 75.0, 80.02, 8.9],
      [76.22, 85.27, 11.31, 8.9],
    ],
  },
  "folder-en": {
    width: 1100,
    height: 340,
    marks: [
      [18.18, 75.0, 80.02, 8.9],
      [76.22, 85.27, 11.31, 8.9],
    ],
  },
};

export function shotFor(browser: BridgeBrowser, step: GuideStep, language: "en" | "es"): Shot | null {
  const name = step === "folder" ? `folder-${language}` : `${browser}-${step}-${language}`;
  const src = sources[name];
  const layout = layouts[name];
  return src && layout ? { src, ...layout } : null;
}
