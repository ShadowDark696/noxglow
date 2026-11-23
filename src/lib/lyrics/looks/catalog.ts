import type { LyricLook } from "./types";
import { enterPresets, exitPresets } from "./presets";

const SPRING = "cubic-bezier(.22,1.28,.36,1)";

function onlyMotion(frame: Keyframe): Keyframe {
  const motion: Keyframe = { transform: frame.transform ?? "none" };
  if (frame.offset !== undefined) motion.offset = frame.offset;
  return motion;
}

function withBlur(frames: Keyframe[], amount: number): Keyframe[] {
  if (frames.length === 0) return frames;
  const last = frames.length - 1;
  return frames.map((frame, index) => {
    if (frame.filter) return frame;
    const ratio = index === 0 ? 1 : index === last ? 0 : 0.3;
    return { ...frame, filter: `blur(${(amount * ratio).toFixed(1)}px)` };
  });
}

function look(
  id: string,
  name: string,
  enter: keyof typeof enterPresets,
  exit: keyof typeof exitPresets,
  durationMs = 520,
  renderer: LyricLook["renderer"] = "dom",
): LyricLook {
  return {
    id,
    name,
    renderer,
    durationMs,
    enter: (element) => {
      const frames = enterPresets[enter] ?? [];
      const words = Array.from(element.querySelectorAll<HTMLElement>(".lyric-word"));
      if (words.length === 0) {
        return element.animate(frames, { duration: durationMs, easing: SPRING, fill: "both" });
      }
      const step = Math.min(70, Math.max(28, 420 / words.length));
      const motion = frames.map(onlyMotion);
      words.forEach((word, index) =>
        word.animate(motion, {
          duration: durationMs,
          delay: index * step,
          easing: SPRING,
          fill: "backwards",
        }),
      );
      return element.animate(
        withBlur(
          frames.map((frame) => ({ opacity: frame.opacity ?? 1 })),
          8,
        ),
        { duration: Math.min(durationMs, 320), easing: SPRING, fill: "backwards" },
      );
    },
    exit: (element) =>
      element.animate(withBlur(exitPresets[exit] ?? [], 14), {
        duration: Math.round(durationMs * 0.6),
        easing: "cubic-bezier(.55,0,.75,.2)",
        fill: "both",
      }),
  };
}

export const baseLooks: LyricLook[] = [
  look("fade", "Fade", "fade", "fade", 420),
  look("rise", "Rise", "rise", "rise"),
  look("blur", "Blur", "blurIn", "blur", 600),
  look("zoom", "Zoom", "zoomIn", "shrink"),
  look("slide", "Slide", "slideLeft", "slideOut"),
  look("flip", "Flip", "flip", "drop", 640),
  look("bounce", "Bounce", "pop", "shrink", 560),
  look("karaoke", "Liquid (default)", "fade", "fade", 300),
];

export const extraLooks: LyricLook[] = [
  look("rain", "Rain", "drop", "drop"),
  look("wall-scrawl", "Wall Scrawl", "rotateIn", "fade"),
  look("teal-sweep", "Teal Sweep", "swipe", "fade", 640),
  look("crt", "CRT", "flicker", "fade", 700, "webgl"),
  look("fisheye-tube", "Fisheye Tube", "zoomOut", "shrink", 700),
  look("horror-stretch", "Horror Stretch", "stretch", "fade", 800),
  look("stacked-poster", "Stacked Poster", "rise", "rise"),
  look("clipped-labels", "Clipped Labels", "wipeDown", "fade", 480),
  look("neon-scatter", "Neon Scatter", "scatter", "blur", 700),
  look("bolt-pop", "Bolt Pop", "pop", "shrink", 420),
  look("marker-drift", "Marker Drift", "slideRight", "slideOut", 700),
  look("prism-rows", "Prism Rows", "swipe", "rise", 560),
  look("swipe-neon", "Swipe Neon", "swipe", "slideOut", 480),
  look("wet-glass", "Wet Glass", "blurIn", "blur", 900, "webgl"),
  look("rubber-sway", "Rubber Sway", "sway", "shrink", 800),
  look("color-burst", "Color Burst", "pop", "grow", 520),
  look("torn-paper", "Torn Paper", "glitch", "fade", 520),
  look("neon-drizzle", "Neon Drizzle", "drop", "blur", 720),
  look("red-stage", "Red Stage", "zoomOut", "fade", 600),
  look("vhs", "VHS", "glitch", "fade", 600, "webgl"),
  look("word-float", "Word Float", "rise", "fade", 760),
  look("flicker-serif", "Flicker Serif", "flicker", "fade", 640),
  look("red-sparkle", "Red Sparkle", "zoomIn", "blur", 520),
  look("wide-stack", "Wide Stack", "slideLeft", "slideOut", 560),
  look("negative-stack", "Negative Stack", "slideRight", "fade", 560),
  look("word-pile", "Word Pile", "rubber", "drop", 800),
  look("lyric-scroll", "Lyric Scroll", "rise", "rise", 640),
  look("tall-white", "Tall White", "stretch", "shrink", 640),
];

export const kineticLooks: LyricLook[] = [
  look("liquid", "Liquid", "fade", "fade", 300),
  look("reveal", "Reveal", "rise", "fade", 520),
  look("glow-stack", "Glow Stack", "blurIn", "blur", 620),
  look("word-pop", "Word Pop", "pop", "shrink", 260),
  look("kinetic", "Kinetic", "fade", "fade", 360),
];

export const videoLooks: LyricLook[] = [
  look("neon-tube", "Neon Tube", "flicker", "blur", 700),
  look("chalk-slant", "Chalk Slant", "rotateIn", "fade", 520),
  look("poster-bold", "Poster Bold", "pop", "shrink", 420),
  look("pink-neon", "Pink Neon", "flicker", "blur", 760),
  look("ember-serif", "Ember Serif", "blurIn", "blur", 820),
  look("warp-duo", "Warp Duo", "sway", "blur", 720),
  look("chrome", "Chrome", "zoomIn", "shrink", 560),
  look("rgb-split", "RGB Split", "glitch", "fade", 520),
  look("outline-fill", "Outline Fill", "rise", "fade", 560),
  look("holo", "Holo", "blurIn", "blur", 700),
  look("fire", "Fire", "rise", "rise", 620),
  look("typewriter-ink", "Typewriter Ink", "fade", "fade", 300),
];

export const allLooks: LyricLook[] = [...kineticLooks, ...videoLooks, ...baseLooks, ...extraLooks];

export function findLook(id: string): LyricLook {
  return allLooks.find((entry) => entry.id === id) ?? baseLooks[0]!;
}
