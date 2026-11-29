import type { LyricLook } from "./types";
import { enterPresets, exitPresets } from "./presets";
import { choreography, perform } from "./motion";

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
  const choreo = choreography[id];
  if (choreo) {
    return {
      id,
      name,
      renderer,
      durationMs,
      enter: (element) => perform(element, choreo.unit, choreo.enter, "backwards"),
      exit: (element) => perform(element, choreo.unit, choreo.exit, "forwards"),
    };
  }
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

export const extraLooks: LyricLook[] = [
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
  look("torn-paper", "Torn Paper", "pop", "fade", 520),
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
  look("motion-blur", "Motion Blur", "swipe", "blur", 520),
];

export const kineticLooks: LyricLook[] = [
  look("liquid", "Liquid", "fade", "fade", 300),
  look("reveal", "Reveal", "rise", "fade", 520),
  look("glow-stack", "Glow Stack", "blurIn", "blur", 620),
  look("word-pop", "Word Pop", "pop", "shrink", 260),
  look("kinetic", "Kinetic", "fade", "fade", 360),
  look("word-block", "Word Block", "fade", "blur", 420),
];

export const videoLooks: LyricLook[] = [
  look("neon-tube", "Neon Tube", "flicker", "blur", 700),
  look("chalk-slant", "Chalk Slant", "rotateIn", "fade", 520),
  look("poster-bold", "Poster Bold", "pop", "shrink", 420),
  look("pink-neon", "Pink Neon", "flicker", "blur", 760),
  look("ember-serif", "Ember Serif", "blurIn", "blur", 820),
  look("warp-duo", "Warp Duo", "sway", "blur", 720),
  look("chrome", "Chrome", "rise", "fade", 520),
  look("rgb-split", "RGB Split", "glitch", "fade", 520),
  look("outline-fill", "Outline Fill", "rise", "fade", 560),
  look("holo", "Holo", "blurIn", "blur", 700),
  look("fire", "Fire", "rise", "rise", 620),
  look("typewriter-ink", "Typewriter Ink", "fade", "fade", 300),
];

export const letterLooks = new Set([
  "poster-bold",
  "neon-tube",
  "pink-neon",
  "chalk-slant",
  "ember-serif",
  "chrome",
  "holo",
  "fire",
  "typewriter-ink",
]);

export const AUTO_LOOK = "auto";

export const allLooks: LyricLook[] = [...kineticLooks, ...videoLooks, ...extraLooks];

export function findLook(id: string): LyricLook {
  return allLooks.find((entry) => entry.id === id) ?? kineticLooks[0]!;
}
