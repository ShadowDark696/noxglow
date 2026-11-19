export interface LyricLook {
  id: string;
  name: string;
  renderer: "dom" | "webgl";
  durationMs: number;
  enter(element: HTMLElement): Animation;
  exit(element: HTMLElement): Animation;
}
