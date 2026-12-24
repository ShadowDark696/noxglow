import "./style.css";
import { Vector2 } from "three";
import { Listener } from "./listen";
import { claim, createPlayer } from "./pulse";
import { recall, remember } from "./sounds";
import type { SoundState } from "./sounds";
import { Stage } from "./stage";
import { DESIGNS, span } from "./world";

const MUSIC = "noxglow-music";
const PINNED = 0.65;
const RELEASES = "https://api.github.com/repos/ShadowDark696/noxglow/releases/latest";

const root = document.documentElement;
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const chapters = [...document.querySelectorAll<HTMLElement>("main > section")];
const marks = [...document.querySelectorAll<HTMLAnchorElement>(".phases a")];
const labels = [...document.querySelectorAll<HTMLElement>(".sources span")];
const design = document.querySelector<HTMLElement>("[data-design]");
const count = document.querySelector<HTMLElement>("[data-count]");
const player = createPlayer();
let here = 0;

function progress(): number {
  const y = scrollY;
  const page = innerHeight;
  for (const [index, chapter] of chapters.entries()) {
    const top = chapter.offsetTop;
    const height = chapter.offsetHeight;
    if (y >= top + height && index < chapters.length - 1) continue;
    const pinned = Math.max(height - page, 1);
    const inside = Math.max(y - top, 0);
    if (inside <= pinned) return index + (PINNED * inside) / pinned;
    return index + PINNED + ((1 - PINNED) * (inside - pinned)) / page;
  }
  return 0;
}

function splitTitles(): void {
  for (const title of document.querySelectorAll<HTMLElement>("[data-split]")) {
    const words = (title.textContent ?? "").trim().split(/\s+/);
    title.setAttribute("aria-label", words.join(" "));
    title.replaceChildren(
      ...words.flatMap((word, index) => {
        const box = document.createElement("span");
        const inner = document.createElement("i");
        box.ariaHidden = "true";
        inner.textContent = word;
        inner.style.transitionDelay = `${index * 55}ms`;
        box.append(inner);
        return [box, " "];
      }),
    );
  }
}

function markChapter(s: number): void {
  const current = Math.max(0, Math.min(Math.round(s - 0.32), chapters.length - 1));
  here = current;
  for (const [index, chapter] of chapters.entries()) {
    const local = s - index;
    chapter.classList.toggle("on", local > -0.12 && local < 0.69);
  }
  for (const [index, mark] of marks.entries()) {
    if (index === current) mark.setAttribute("aria-current", "true");
    else mark.removeAttribute("aria-current");
  }
  root.classList.toggle("day", s > 4.84 && s < 5.75);
}

function wireSound(): Listener {
  const button = document.querySelector<HTMLButtonElement>("[data-sound]");
  const text = button?.querySelector("b");
  let wanted = recall(MUSIC);
  let playing = false;
  let state: SoundState = "waiting";
  let context: AudioContext | undefined;
  const settle = (): void => {
    playing = wanted && state === "on" && context !== undefined;
    if (playing && context) player.play(context);
    else player.pause();
    root.classList.toggle("playing", playing);
    button?.setAttribute("aria-pressed", String(playing));
    if (text) text.textContent = playing ? "Pause" : "Play something";
  };
  const listener = new Listener(document.querySelector<HTMLButtonElement>("[data-foley]"), (now, source) => {
    state = now;
    context = source;
    settle();
  });
  button?.addEventListener("click", () => {
    wanted = !playing;
    remember(MUSIC, wanted);
    claim(wanted ? "playback" : "auto");
    if (wanted) listener.sounds.enable();
    settle();
  });
  return listener;
}

interface Release {
  tag_name: string;
  assets: { name: string; browser_download_url: string }[];
}

async function wireDownloads(): Promise<void> {
  const response = await fetch(RELEASES);
  if (!response.ok) return;
  const release = (await response.json()) as Release;
  for (const link of document.querySelectorAll<HTMLAnchorElement>("[data-file]")) {
    const ending = link.dataset["file"] ?? "";
    const asset = release.assets.find(({ name }) => name.endsWith(ending));
    if (asset) link.href = asset.browser_download_url;
  }
  for (const tag of document.querySelectorAll("[data-version]")) tag.textContent = release.tag_name;
}

function start(stage: Stage, video: HTMLVideoElement, listener: Listener, calm: () => void): void {
  const pointer = new Vector2();
  const wanted = new Vector2();
  let shown = progress();
  let clock = 0;
  let intro = still || shown > 0.3 ? 1 : 0;
  let before = performance.now();
  let request = 0;
  let skipped = 0;
  let steady = 0;
  const opened = performance.now();
  let last = 0;
  let beatGap = 16.7;
  let touched = performance.now();
  const stir = (): void => {
    touched = performance.now();
  };
  const resting = (): boolean =>
    performance.now() - touched > 2500 &&
    intro === 1 &&
    (shown < 1.7 || shown > 3.02) &&
    Math.abs(progress() - shown) < 0.002 &&
    pointer.distanceTo(wanted) < 0.004 &&
    !root.classList.contains("playing");

  const draw = (now: number): void => {
    request = requestAnimationFrame(draw);
    const gap = now - last;
    last = now;
    if (gap > 2 && gap < 40) beatGap += (gap - beatGap) * 0.05;
    skipped += 1;
    const rest = resting();
    if (skipped < Math.max(1, Math.floor(17.2 / beatGap)) * (rest ? 2 : 1)) return;
    skipped = 0;
    const step = Math.min((now - before) / 1000, 0.1);
    before = now;
    clock += step * (still ? 0.12 : 1);
    steady = gap < 26 ? steady + 1 : 0;
    if (intro > 0 || steady > 2 || now - opened > 450) intro = Math.min(1, intro + step / 1.5);
    if (intro === 1 || shown > 0.12) calm();
    shown += (progress() - shown) * (still ? 1 : 1 - Math.exp(-step * 7));
    pointer.lerp(wanted, 1 - Math.exp(-step * 4));
    const { beat } = player.read(clock, still);
    const watching = shown > 0.4 && shown < 2.05;
    if (watching && video.paused) void video.play().catch(() => undefined);
    if (!watching && !video.paused) video.pause();
    const moment = { s: shown, time: clock + 40, beat, intro, pointer, pixel: 1 };
    stage.render(moment, rest);
    markChapter(shown);
    listener.follow(stage, shown, here, step, pointer);
    if (shown > 2.6 && shown < 4) {
      const [, name] = DESIGNS[stage.world.front] ?? DESIGNS[0];
      if (design && design.textContent !== name) {
        design.textContent = name;
        design.getAnimations().forEach((animation) => animation.cancel());
        if (!still) {
          design.animate(
            [
              { transform: "translateY(0.35em)", opacity: 0 },
              { transform: "none", opacity: 1 },
            ],
            { duration: 320, easing: "cubic-bezier(.2,.8,.2,1)" },
          );
        }
        if (count) count.textContent = String(stage.world.front + 1).padStart(2, "0");
      }
    }
    if (shown > 3.8 && shown < 4.9) {
      for (const [index, label] of labels.entries()) {
        const { x, y } = stage.label(index);
        label.style.left = `${x}%`;
        label.style.top = `${y}%`;
        label.style.opacity = String(span(4.0, 4.1, 4.54, 4.62, shown));
      }
    }
  };

  for (const kind of ["scroll", "wheel", "pointermove", "pointerdown", "touchmove", "keydown"])
    addEventListener(kind, stir, { passive: true });
  addEventListener(
    "pointermove",
    (event) => {
      if (event.pointerType === "mouse")
        wanted.set((event.clientX / innerWidth) * 2 - 1, 1 - (event.clientY / innerHeight) * 2);
    },
    { passive: true },
  );
  stage.settle({ s: shown, time: 40, beat: 0, intro: 1, pointer, pixel: 1 });
  let width = 0;
  let height = 0;
  new ResizeObserver(([entry]) => {
    if (!entry || (entry.contentRect.width === width && entry.contentRect.height === height)) return;
    ({ width, height } = entry.contentRect);
    stage.resize();
  }).observe(document.querySelector("canvas") ?? document.body);
  document.addEventListener("visibilitychange", () => {
    cancelAnimationFrame(request);
    before = performance.now();
    if (!document.hidden) request = requestAnimationFrame(draw);
  });
  request = requestAnimationFrame(draw);
}

function settled(): Promise<void> {
  return new Promise((resolve) => {
    const started = performance.now();
    const look = (): void => {
      const painted = performance.getEntriesByType("paint").length > 0;
      if (painted || performance.now() - started > 900) setTimeout(resolve, 30);
      else requestAnimationFrame(look);
    };
    requestAnimationFrame(look);
  });
}

async function boot(): Promise<void> {
  splitTitles();
  const listener = wireSound();
  void wireDownloads().catch(() => undefined);
  const canvas = document.querySelector("canvas");
  const video = document.querySelector<HTMLVideoElement>("#film");
  if (!canvas || !video) return;
  try {
    await document.fonts.load("256px Gloock", "Noxglow$");
    const light = innerWidth < 760 || matchMedia("(pointer: coarse)").matches;
    await settled();
    const stage = new Stage(canvas, video, light);
    await stage.open();
    const calm = new Promise<void>((done) => start(stage, video, listener, done));
    root.classList.add("live");
    canvas.addEventListener("webglcontextlost", () => root.classList.remove("live"));
    canvas.addEventListener("webglcontextrestored", () => root.classList.add("live"));
    await stage.polish();
    await calm;
    const quiet =
      (window as Partial<Window>).requestIdleCallback ?? ((run: () => void) => setTimeout(run, 400));
    quiet(() => void listener.sounds.prepare().catch(() => undefined));
    video.preload = "auto";
    await stage.furnish();
  } catch {
    root.classList.add("flat");
    for (const chapter of chapters) chapter.classList.add("on");
  }
}

void boot();
