type Frames = Keyframe[];

interface Beat {
  move?: Frames;
  paint?: Frames;
  duration: number;
  easing?: string;
  step?: number;
  order?: "forward" | "reverse" | "middle" | "random";
}

export interface Choreo {
  unit: "line" | "word" | "letter";
  enter: Beat;
  exit: Beat;
}

const SPRING = "cubic-bezier(.22,1.28,.36,1)";
const SNAP = "cubic-bezier(.2,1.6,.4,1)";
const SOFT = "cubic-bezier(.16,1,.3,1)";
const FALL = "cubic-bezier(.55,0,.75,.2)";
const LINEAR = "linear";

function jitter(seed: number): number {
  const value = Math.sin(seed * 12.9898) * 43758.5453;
  return value - Math.floor(value);
}

function orderOf(count: number, order: Beat["order"], salt: number): number[] {
  const list = Array.from({ length: count }, (_, index) => index);
  if (order === "reverse") return list.reverse();
  if (order === "middle") {
    const centre = (count - 1) / 2;
    return list.map((index) => Math.round(Math.abs(index - centre) * 2));
  }
  if (order === "random") return list.map((index) => Math.floor(jitter(index + salt) * count));
  return list;
}

function resolve(frames: Frames, index: number): Frames {
  return frames.map((frame) => {
    const next: Keyframe = {};
    for (const [key, value] of Object.entries(frame)) {
      next[key] =
        typeof value === "string" ? value.replaceAll("$r", (jitter(index) * 2 - 1).toFixed(3)) : value;
    }
    return next;
  });
}

function signed(frames: Frames, sign: number): Frames {
  return frames.map((frame) => {
    const next: Keyframe = { ...frame };
    if (typeof frame.transform === "string") next.transform = frame.transform.replaceAll("$s", String(sign));
    return next;
  });
}

function targets(line: HTMLElement, unit: Choreo["unit"]): HTMLElement[] {
  if (unit === "line") return [line];
  if (unit === "letter") {
    const letters = Array.from(line.querySelectorAll<HTMLElement>(".lyric-char"));
    if (letters.length > 0) return letters;
  }
  const words = Array.from(line.querySelectorAll<HTMLElement>(".lyric-word"));
  return words.length > 0 ? words : [line];
}

function ownPaint(letters: HTMLElement[]): void {
  const spots = letters.map((letter) => {
    const word = letter.parentElement;
    if (!word || !getComputedStyle(word).backgroundClip.includes("text")) return null;
    const wordBox = word.getBoundingClientRect();
    const box = letter.getBoundingClientRect();
    const ratio = word.offsetWidth / Math.max(1, wordBox.width);
    return {
      width: word.offsetWidth,
      left: (box.left - wordBox.left) * ratio,
      top: (box.top - wordBox.top) * ratio,
      height: word.offsetHeight,
    };
  });
  letters.forEach((letter, index) => {
    const spot = spots[index];
    if (!spot) return;
    letter.style.backgroundImage = "inherit";
    letter.style.backgroundRepeat = "no-repeat";
    letter.style.backgroundSize = `${spot.width}px ${spot.height}px`;
    letter.style.backgroundPosition = `${-spot.left}px ${-spot.top}px`;
    letter.style.backgroundClip = "text";
    letter.style.setProperty("-webkit-background-clip", "text");
    letter.style.setProperty("-webkit-text-fill-color", "transparent");
  });
}

function softPaint(frames: Frames): Frames {
  const hasOpacity = frames.some((frame) => frame.opacity !== undefined);
  return frames.map((frame) => {
    const next: Keyframe = { ...frame };
    let filter =
      typeof frame.filter === "string" && frame.filter !== "none"
        ? frame.filter.replace(/brightness\(([\d.]+)\)/g, (_, value: string) =>
            Number(value) > 1 ? "brightness(1)" : `brightness(${value})`,
          )
        : "";
    if (hasOpacity) {
      delete next.opacity;
      filter = `opacity(${Number(frame.opacity ?? 1)}) ${filter}`.trim();
    }
    if (filter) next.filter = filter;
    return next;
  });
}

export function perform(line: HTMLElement, unit: Choreo["unit"], beat: Beat, fill: FillMode): Animation {
  const items = targets(line, unit);
  items.forEach((item) => {
    if (item !== line && getComputedStyle(item).display === "inline") item.style.display = "inline-block";
  });
  if (unit === "letter" && items[0]?.classList.contains("lyric-char")) ownPaint(items);
  const slots = orderOf(items.length, beat.order, items.length);
  const step = beat.step ?? Math.min(70, Math.max(18, 420 / Math.max(1, items.length)));
  let last: Animation | null = null;
  let lastEnd = -1;
  items.forEach((item, index) => {
    const delay = (slots[index] ?? index) * step;
    const sign = index % 2 === 0 ? 1 : -1;
    const timing: KeyframeAnimationOptions = {
      duration: beat.duration,
      delay,
      easing: beat.easing ?? SPRING,
      fill,
    };
    if (beat.move) {
      const moved = item.animate(signed(resolve(beat.move, index), sign), { ...timing, composite: "add" });
      if (delay + beat.duration > lastEnd) {
        last = moved;
        lastEnd = delay + beat.duration;
      }
    }
    if (beat.paint) {
      const frames = resolve(beat.paint, index + 7);
      const painted = item.animate(fill === "backwards" ? softPaint(frames) : frames, timing);
      if (delay + beat.duration >= lastEnd) {
        last = painted;
        lastEnd = delay + beat.duration;
      }
    }
  });
  return last ?? line.animate([{ opacity: 1 }, { opacity: 1 }], { duration: 1 });
}

const still = "translate(0, 0)";

export const choreography: Record<string, Choreo> = {
  reveal: {
    unit: "word",
    enter: {
      move: [{ transform: "translateY(70%)" }, { transform: still }],
      paint: [
        { clipPath: "inset(0 0 100% 0)", opacity: 0 },
        { clipPath: "inset(0 0 0% 0)", opacity: 1 },
      ],
      duration: 620,
      easing: SOFT,
      step: 55,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(-60%)" }],
      paint: [{ clipPath: "inset(0 0 0% 0)" }, { clipPath: "inset(100% 0 0 0)" }],
      duration: 320,
      easing: FALL,
      step: 20,
    },
  },
  "glow-stack": {
    unit: "word",
    enter: {
      move: [{ transform: "scale(1.12)" }, { transform: still }],
      paint: [
        { filter: "blur(16px) brightness(3)", opacity: 0 },
        { filter: "blur(4px) brightness(1.8)", opacity: 1, offset: 0.4 },
        { filter: "blur(0) brightness(1)", opacity: 1 },
      ],
      duration: 760,
      easing: SOFT,
      step: 60,
    },
    exit: {
      paint: [
        { filter: "blur(0) brightness(1)", opacity: 1 },
        { filter: "blur(14px) brightness(2.6)", opacity: 0 },
      ],
      duration: 420,
      easing: FALL,
      step: 15,
    },
  },
  "word-pop": {
    unit: "line",
    enter: {
      move: [
        { transform: "scale(0.2) rotate(calc($r * 14deg))" },
        { transform: "scale(1.22) rotate(calc($r * -4deg))", offset: 0.55 },
        { transform: "scale(0.95)", offset: 0.8 },
        { transform: still },
      ],
      paint: [{ opacity: 0 }, { opacity: 1, offset: 0.3 }, { opacity: 1 }],
      duration: 300,
      easing: LINEAR,
    },
    exit: {
      move: [{ transform: still }, { transform: "scale(1.6)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(6px)" },
      ],
      duration: 160,
      easing: FALL,
    },
  },
  kinetic: {
    unit: "word",
    enter: {
      move: [{ transform: "translateX(calc($s * 70%)) skewX(calc($s * -18deg))" }, { transform: still }],
      paint: [{ opacity: 0 }, { opacity: 1 }],
      duration: 460,
      easing: SNAP,
      step: 45,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateX(calc($s * -60%)) skewX(calc($s * 18deg))" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 260,
      easing: FALL,
      step: 18,
    },
  },
  "word-block": {
    unit: "word",
    enter: {
      move: [{ transform: "translateY(110%)" }, { transform: still }],
      paint: [{ clipPath: "inset(100% 0 0 0)" }, { clipPath: "inset(0 0 0 0)" }],
      duration: 440,
      easing: SNAP,
      step: 50,
    },
    exit: {
      move: [{ transform: still }, { transform: "scaleY(0)" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 260,
      easing: FALL,
      step: 25,
      order: "reverse",
    },
  },
  "neon-tube": {
    unit: "letter",
    enter: {
      paint: [
        { opacity: 0, filter: "brightness(0.3)" },
        { opacity: 1, filter: "brightness(2.2)", offset: 0.12 },
        { opacity: 0.15, filter: "brightness(0.4)", offset: 0.2 },
        { opacity: 1, filter: "brightness(1.8)", offset: 0.32 },
        { opacity: 0.5, filter: "brightness(0.8)", offset: 0.45 },
        { opacity: 1, filter: "brightness(1)" },
      ],
      duration: 620,
      easing: LINEAR,
      step: 38,
      order: "random",
    },
    exit: {
      paint: [{ opacity: 1 }, { opacity: 0.2, offset: 0.25 }, { opacity: 0.9, offset: 0.4 }, { opacity: 0 }],
      duration: 300,
      easing: LINEAR,
      step: 12,
      order: "random",
    },
  },
  "pink-neon": {
    unit: "letter",
    enter: {
      move: [{ transform: "scale(1.15)" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "blur(6px) saturate(3)" },
        { opacity: 0.9, filter: "blur(1px) saturate(2)", offset: 0.25 },
        { opacity: 0.3, offset: 0.4 },
        { opacity: 1, filter: "blur(0) saturate(1)" },
      ],
      duration: 820,
      easing: SOFT,
      step: 30,
      order: "middle",
    },
    exit: {
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0.4, filter: "blur(2px)", offset: 0.3 },
        { opacity: 0, filter: "blur(8px)" },
      ],
      duration: 380,
      easing: FALL,
      step: 10,
      order: "middle",
    },
  },
  "chalk-slant": {
    unit: "letter",
    enter: {
      move: [{ transform: "translateY(-8%) rotate(-6deg)" }, { transform: still }],
      paint: [
        { clipPath: "inset(0 100% 0 0)", opacity: 0.6 },
        { clipPath: "inset(0 0% 0 0)", opacity: 1 },
      ],
      duration: 260,
      easing: "cubic-bezier(.3,.7,.4,1)",
      step: 42,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateX(12%)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(5px)" },
      ],
      duration: 340,
      easing: FALL,
      step: 8,
    },
  },
  "poster-bold": {
    unit: "letter",
    enter: {
      move: [
        { transform: "scale(2.6) rotate(calc($r * 20deg))" },
        { transform: "scale(0.9)", offset: 0.6 },
        { transform: still },
      ],
      paint: [{ opacity: 0 }, { opacity: 1, offset: 0.25 }, { opacity: 1 }],
      duration: 380,
      easing: "cubic-bezier(.5,0,.3,1)",
      step: 34,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(140%) rotate(calc($r * 40deg))" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 380,
      easing: FALL,
      step: 16,
      order: "random",
    },
  },
  "ember-serif": {
    unit: "letter",
    enter: {
      move: [{ transform: "translateY(45%)" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "blur(6px) brightness(3) sepia(1)" },
        { opacity: 1, filter: "blur(1px) brightness(1.8) sepia(0.6)", offset: 0.5 },
        { opacity: 1, filter: "blur(0) brightness(1) sepia(0)" },
      ],
      duration: 900,
      easing: SOFT,
      step: 34,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(-70%) rotate(calc($r * 25deg))" }],
      paint: [
        { opacity: 1, filter: "blur(0) brightness(1)" },
        { opacity: 0.6, filter: "blur(1px) brightness(2.4) sepia(1)", offset: 0.3 },
        { opacity: 0, filter: "blur(4px) brightness(0.6)" },
      ],
      duration: 620,
      easing: "cubic-bezier(.3,0,.6,1)",
      step: 18,
      order: "random",
    },
  },
  "warp-duo": {
    unit: "word",
    enter: {
      move: [
        { transform: "scaleX(2.8) skewX(-30deg)" },
        { transform: "scaleX(0.92) skewX(6deg)", offset: 0.6 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "blur(8px)" },
        { opacity: 1, filter: "blur(0)" },
      ],
      duration: 620,
      easing: SOFT,
      step: 60,
    },
    exit: {
      move: [{ transform: still }, { transform: "scaleX(3) skewX(30deg)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(10px)" },
      ],
      duration: 360,
      easing: FALL,
      step: 20,
    },
  },
  chrome: {
    unit: "letter",
    enter: {
      move: [{ transform: "perspective(400px) rotateX(95deg)" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "brightness(3)" },
        { opacity: 1, filter: "brightness(1.6)", offset: 0.5 },
        { opacity: 1, filter: "brightness(1)" },
      ],
      duration: 560,
      easing: SNAP,
      step: 32,
    },
    exit: {
      move: [{ transform: still }, { transform: "perspective(400px) rotateX(-95deg)" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 300,
      easing: FALL,
      step: 10,
    },
  },
  "rgb-split": {
    unit: "word",
    enter: {
      move: [
        { transform: "translateX(-14px)" },
        { transform: "translateX(10px)", offset: 0.2 },
        { transform: "translateX(-6px)", offset: 0.4 },
        { transform: "translateX(3px)", offset: 0.6 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, textShadow: "-10px 0 #ff2a55, 10px 0 #2af0ff" },
        { opacity: 1, textShadow: "6px 0 #ff2a55, -6px 0 #2af0ff", offset: 0.3 },
        { opacity: 1, textShadow: "-2px 0 #ff2a55, 2px 0 #2af0ff", offset: 0.7 },
        { opacity: 1, textShadow: "0 0 transparent, 0 0 transparent" },
      ],
      duration: 420,
      easing: "steps(8, end)",
      step: 40,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateX(16px) skewX(20deg)" }],
      paint: [
        { opacity: 1, textShadow: "0 0 transparent, 0 0 transparent" },
        { opacity: 0, textShadow: "12px 0 #ff2a55, -12px 0 #2af0ff" },
      ],
      duration: 240,
      easing: "steps(5, end)",
      step: 14,
    },
  },
  "outline-fill": {
    unit: "word",
    enter: {
      move: [{ transform: "translateY(35%)" }, { transform: still }],
      paint: [
        { opacity: 0, letterSpacing: "0.35em" },
        { opacity: 1, letterSpacing: "normal" },
      ],
      duration: 640,
      easing: SOFT,
      step: 50,
    },
    exit: {
      paint: [
        { opacity: 1, letterSpacing: "normal" },
        { opacity: 0, letterSpacing: "0.4em" },
      ],
      duration: 340,
      easing: FALL,
      step: 16,
    },
  },
  holo: {
    unit: "letter",
    enter: {
      move: [{ transform: "perspective(500px) rotateY(80deg)" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "hue-rotate(180deg) brightness(2)" },
        { opacity: 1, filter: "hue-rotate(0deg) brightness(1)" },
      ],
      duration: 700,
      easing: SOFT,
      step: 26,
    },
    exit: {
      move: [{ transform: still }, { transform: "perspective(500px) rotateY(-80deg)" }],
      paint: [
        { opacity: 1, filter: "hue-rotate(0deg)" },
        { opacity: 0, filter: "hue-rotate(-180deg)" },
      ],
      duration: 360,
      easing: FALL,
      step: 10,
    },
  },
  fire: {
    unit: "letter",
    enter: {
      move: [
        { transform: "translateY(70%) scale(0.6, 1.7)" },
        { transform: "translateY(-10%) scale(1.08, 1.2)", offset: 0.35 },
        { transform: "translateY(3%) scale(0.96, 0.94)", offset: 0.55 },
        { transform: "translateY(-2%) scale(1.02, 1.05)", offset: 0.75 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "brightness(2.6) drop-shadow(0 -0.2em 0.35em #ff7a00)" },
        { opacity: 1, filter: "brightness(2) drop-shadow(0 -0.25em 0.4em #ff5a00)", offset: 0.3 },
        { opacity: 0.75, filter: "brightness(1.4) drop-shadow(0 -0.15em 0.3em #ff3d00)", offset: 0.45 },
        { opacity: 1, filter: "brightness(1.6) drop-shadow(0 -0.2em 0.3em #ff5a00)", offset: 0.6 },
        { opacity: 0.9, filter: "brightness(1.2) drop-shadow(0 -0.1em 0.2em #ff3d00)", offset: 0.75 },
        { opacity: 1, filter: "brightness(1) drop-shadow(0 0 0 transparent)" },
      ],
      duration: 900,
      easing: "cubic-bezier(.25,.8,.35,1)",
      step: 28,
      order: "random",
    },
    exit: {
      move: [
        { transform: still },
        { transform: "translateY(-30%) scale(0.9, 1.3) rotate(calc($r * 8deg))", offset: 0.4 },
        { transform: "translateY(-120%) scale(0.3, 1.9) rotate(calc($r * 20deg))" },
      ],
      paint: [
        { opacity: 1, filter: "brightness(1) blur(0)" },
        {
          opacity: 1,
          filter: "brightness(2.2) blur(0.5px) drop-shadow(0 -0.4em 0.5em #ff5a00)",
          offset: 0.35,
        },
        { opacity: 0, filter: "brightness(1.4) blur(5px) drop-shadow(0 -0.6em 0.8em #ff2a00)" },
      ],
      duration: 620,
      easing: "cubic-bezier(.4,0,.7,.5)",
      step: 16,
      order: "random",
    },
  },
  "typewriter-ink": {
    unit: "letter",
    enter: {
      move: [{ transform: "translateY(-14%)" }, { transform: still }],
      paint: [{ opacity: 0 }, { opacity: 1, offset: 0.05 }, { opacity: 1 }],
      duration: 120,
      easing: "steps(2, end)",
      step: 34,
    },
    exit: {
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 40,
      easing: "steps(1, end)",
      step: 12,
      order: "reverse",
    },
  },
  "wall-scrawl": {
    unit: "word",
    enter: {
      move: [{ transform: "scale(1.25) rotate(calc($r * 8deg))" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "blur(10px)" },
        { opacity: 1, filter: "blur(2px)", offset: 0.35 },
        { opacity: 1, filter: "blur(0)" },
      ],
      duration: 420,
      easing: SOFT,
      step: 90,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(18%) scaleY(1.2)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(8px)" },
      ],
      duration: 520,
      easing: "cubic-bezier(.5,0,.9,.6)",
      step: 30,
      order: "random",
    },
  },
  "teal-sweep": {
    unit: "line",
    enter: {
      move: [{ transform: "translateX(-4%)" }, { transform: still }],
      paint: [
        { clipPath: "inset(-20% 100% -20% 0)", opacity: 1 },
        { clipPath: "inset(-20% 0% -20% 0)", opacity: 1 },
      ],
      duration: 620,
      easing: "cubic-bezier(.65,0,.35,1)",
    },
    exit: {
      paint: [{ clipPath: "inset(-20% 0 -20% 0%)" }, { clipPath: "inset(-20% 0 -20% 100%)" }],
      duration: 380,
      easing: "cubic-bezier(.65,0,.35,1)",
    },
  },
  crt: {
    unit: "line",
    enter: {
      move: [
        { transform: "scaleY(0.02) scaleX(0.1)" },
        { transform: "scaleY(0.02) scaleX(1)", offset: 0.35 },
        { transform: "scaleY(1.08)", offset: 0.7 },
        { transform: still },
      ],
      paint: [
        { opacity: 1, filter: "brightness(4)" },
        { opacity: 1, filter: "brightness(2.5)", offset: 0.35 },
        { opacity: 1, filter: "brightness(1)" },
      ],
      duration: 560,
      easing: "cubic-bezier(.5,0,.3,1)",
    },
    exit: {
      move: [
        { transform: still },
        { transform: "scaleY(0.02) scaleX(1)", offset: 0.5 },
        { transform: "scaleY(0.02) scaleX(0)" },
      ],
      paint: [
        { filter: "brightness(1)" },
        { filter: "brightness(4)", offset: 0.5 },
        { filter: "brightness(0)" },
      ],
      duration: 380,
      easing: "cubic-bezier(.6,0,.4,1)",
    },
  },
  "fisheye-tube": {
    unit: "line",
    enter: {
      move: [{ transform: "scale(0.2)" }, { transform: "scale(1.12)", offset: 0.65 }, { transform: still }],
      paint: [
        { opacity: 0, filter: "blur(14px)" },
        { opacity: 1, filter: "blur(0)" },
      ],
      duration: 620,
      easing: SOFT,
    },
    exit: {
      move: [{ transform: still }, { transform: "scale(2.6)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(18px)" },
      ],
      duration: 380,
      easing: FALL,
    },
  },
  "horror-stretch": {
    unit: "word",
    enter: {
      move: [
        { transform: "scaleY(3.2) skewX(14deg)" },
        { transform: "scaleY(0.8) skewX(-8deg)", offset: 0.4 },
        { transform: "scaleY(1.15) skewX(4deg) translateX(3px)", offset: 0.6 },
        { transform: "translateX(-3px)", offset: 0.75 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "blur(6px)" },
        { opacity: 1, filter: "blur(0)" },
      ],
      duration: 860,
      easing: "cubic-bezier(.3,.6,.3,1)",
      step: 110,
    },
    exit: {
      move: [{ transform: still }, { transform: "scaleY(4) translateY(30%)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(10px)" },
      ],
      duration: 520,
      easing: FALL,
      step: 40,
      order: "random",
    },
  },
  "stacked-poster": {
    unit: "word",
    enter: {
      move: [
        { transform: "translateY(-160%)" },
        { transform: "translateY(8%)", offset: 0.7 },
        { transform: "translateY(-3%)", offset: 0.85 },
        { transform: still },
      ],
      paint: [{ opacity: 0 }, { opacity: 1, offset: 0.3 }, { opacity: 1 }],
      duration: 560,
      easing: "cubic-bezier(.5,0,.5,1)",
      step: 80,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(-120%)" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 320,
      easing: FALL,
      step: 30,
      order: "reverse",
    },
  },
  "clipped-labels": {
    unit: "word",
    enter: {
      move: [{ transform: "rotate(calc($r * 9deg)) translateY(-20%)" }, { transform: still }],
      paint: [{ clipPath: "inset(0 0 100% 0)" }, { clipPath: "inset(0 0 0% 0)" }],
      duration: 420,
      easing: SNAP,
      step: 75,
    },
    exit: {
      move: [{ transform: still }, { transform: "rotate(calc($r * 16deg)) translateY(30%)" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 360,
      easing: FALL,
      step: 25,
      order: "random",
    },
  },
  "neon-scatter": {
    unit: "word",
    enter: {
      move: [
        { transform: "translate(calc($r * 140px), calc($s * 90px)) rotate(calc($r * 30deg)) scale(0.6)" },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "blur(8px) brightness(2)" },
        { opacity: 1, filter: "blur(0) brightness(1)" },
      ],
      duration: 760,
      easing: SOFT,
      step: 40,
      order: "random",
    },
    exit: {
      move: [
        { transform: still },
        { transform: "translate(calc($r * 160px), calc($s * -80px)) rotate(calc($r * 30deg)) scale(0.7)" },
      ],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(10px)" },
      ],
      duration: 440,
      easing: FALL,
      step: 15,
      order: "random",
    },
  },
  "bolt-pop": {
    unit: "word",
    enter: {
      move: [
        { transform: "scale(0) translate(-10px, 6px)" },
        { transform: "scale(1.25) translate(6px, -4px)", offset: 0.35 },
        { transform: "scale(0.94) translate(-4px, 2px)", offset: 0.55 },
        { transform: "scale(1.04) translate(2px, 0)", offset: 0.75 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "brightness(3)" },
        { opacity: 1, filter: "brightness(2)", offset: 0.35 },
        { opacity: 1, filter: "brightness(1)" },
      ],
      duration: 400,
      easing: "steps(10, end)",
      step: 55,
    },
    exit: {
      move: [{ transform: still }, { transform: "scaleX(0) scaleY(1.4)" }],
      paint: [
        { opacity: 1, filter: "brightness(1)" },
        { opacity: 0, filter: "brightness(3)" },
      ],
      duration: 200,
      easing: FALL,
      step: 15,
    },
  },
  "marker-drift": {
    unit: "word",
    enter: {
      move: [{ transform: "translateY(10%) rotate(-2deg)" }, { transform: still }],
      paint: [{ clipPath: "inset(-10% 100% -10% 0)" }, { clipPath: "inset(-10% 0% -10% 0)" }],
      duration: 520,
      easing: "cubic-bezier(.45,.05,.3,1)",
      step: 120,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateX(18%) rotate(2deg)" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 420,
      easing: FALL,
      step: 25,
    },
  },
  "prism-rows": {
    unit: "word",
    enter: {
      move: [{ transform: "translateY(calc($s * 110%))" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "hue-rotate(160deg) saturate(2)" },
        { opacity: 1, filter: "hue-rotate(0deg) saturate(1)" },
      ],
      duration: 560,
      easing: SPRING,
      step: 50,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(calc($s * -90%))" }],
      paint: [
        { opacity: 1, filter: "hue-rotate(0deg)" },
        { opacity: 0, filter: "hue-rotate(-160deg)" },
      ],
      duration: 320,
      easing: FALL,
      step: 15,
    },
  },
  "swipe-neon": {
    unit: "word",
    enter: {
      move: [
        { transform: "translateX(-130%) skewX(-24deg)" },
        { transform: "skewX(6deg)", offset: 0.75 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "blur(10px) brightness(2.5)" },
        { opacity: 1, filter: "blur(0) brightness(1)" },
      ],
      duration: 380,
      easing: SOFT,
      step: 40,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateX(130%) skewX(-24deg)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(10px)" },
      ],
      duration: 260,
      easing: FALL,
      step: 18,
      order: "reverse",
    },
  },
  "wet-glass": {
    unit: "word",
    enter: {
      move: [{ transform: "translateY(-18%) scaleY(1.15)" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "blur(18px)" },
        { opacity: 1, filter: "blur(3px)", offset: 0.6 },
        { opacity: 1, filter: "blur(0)" },
      ],
      duration: 1000,
      easing: SOFT,
      step: 70,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(35%) scaleY(1.4)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(14px)" },
      ],
      duration: 620,
      easing: "cubic-bezier(.5,0,.8,.5)",
      step: 40,
      order: "random",
    },
  },
  "rubber-sway": {
    unit: "word",
    enter: {
      move: [
        { transform: "scale(1.5, 0.4)" },
        { transform: "scale(0.8, 1.25)", offset: 0.35 },
        { transform: "scale(1.1, 0.9)", offset: 0.6 },
        { transform: "scale(0.97, 1.03)", offset: 0.8 },
        { transform: still },
      ],
      paint: [{ opacity: 0 }, { opacity: 1, offset: 0.2 }, { opacity: 1 }],
      duration: 820,
      easing: LINEAR,
      step: 70,
    },
    exit: {
      move: [{ transform: still }, { transform: "scale(1.4, 0.2)" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 280,
      easing: FALL,
      step: 20,
    },
  },
  "color-burst": {
    unit: "word",
    enter: {
      move: [
        { transform: "scale(0) rotate(-20deg)" },
        { transform: "scale(1.3) rotate(4deg)", offset: 0.6 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "hue-rotate(300deg) saturate(3)" },
        { opacity: 1, filter: "hue-rotate(0deg) saturate(1)" },
      ],
      duration: 560,
      easing: "cubic-bezier(.3,.7,.3,1)",
      step: 55,
      order: "middle",
    },
    exit: {
      move: [{ transform: still }, { transform: "scale(1.9)" }],
      paint: [
        { opacity: 1, filter: "saturate(1)" },
        { opacity: 0, filter: "saturate(4) blur(6px)" },
      ],
      duration: 300,
      easing: FALL,
      step: 15,
      order: "middle",
    },
  },
  "torn-paper": {
    unit: "word",
    enter: {
      move: [
        { transform: "translateY(-45%) rotate(calc($r * 16deg)) scale(1.35)" },
        { transform: "translateY(4%) rotate(calc($r * -3deg)) scale(0.95)", offset: 0.55 },
        { transform: "translateY(-1%) scale(1.01)", offset: 0.8 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "drop-shadow(0 0.4em 0.3em rgba(0,0,0,0.5))" },
        { opacity: 1, filter: "drop-shadow(0 0.05em 0.05em rgba(0,0,0,0.55))", offset: 0.55 },
        { opacity: 1, filter: "drop-shadow(0 0.06em 0.05em rgba(0,0,0,0.55))" },
      ],
      duration: 460,
      easing: "cubic-bezier(.4,0,.3,1)",
      step: 85,
    },
    exit: {
      move: [{ transform: still }, { transform: "translate(calc($r * 40%), 90%) rotate(calc($r * 50deg))" }],
      paint: [{ opacity: 1 }, { opacity: 1, offset: 0.6 }, { opacity: 0 }],
      duration: 460,
      easing: FALL,
      step: 35,
      order: "random",
    },
  },
  "neon-drizzle": {
    unit: "word",
    enter: {
      move: [
        { transform: "translateY(-140%) scaleY(1.4)" },
        { transform: "translateY(0) scale(1.12, 0.86)", offset: 0.6 },
        { transform: "scale(0.97, 1.04)", offset: 0.8 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "blur(4px)" },
        { opacity: 1, filter: "blur(0)" },
      ],
      duration: 680,
      easing: "cubic-bezier(.5,0,.5,1)",
      step: 90,
      order: "random",
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(80%) scaleY(1.6)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(8px)" },
      ],
      duration: 460,
      easing: FALL,
      step: 30,
      order: "random",
    },
  },
  "red-stage": {
    unit: "line",
    enter: {
      move: [{ transform: "scale(1.18)" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "brightness(0)" },
        { opacity: 1, filter: "brightness(2.4)", offset: 0.3 },
        { opacity: 1, filter: "brightness(1)" },
      ],
      duration: 700,
      easing: SOFT,
    },
    exit: {
      paint: [
        { opacity: 1, filter: "brightness(1)" },
        { opacity: 0, filter: "brightness(0)" },
      ],
      duration: 340,
      easing: FALL,
    },
  },
  vhs: {
    unit: "line",
    enter: {
      move: [
        { transform: "translateX(-8%) skewX(18deg)" },
        { transform: "translateX(5%) skewX(-10deg)", offset: 0.2 },
        { transform: "translateX(-2%)", offset: 0.4 },
        { transform: "translateY(4%)", offset: 0.6 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "contrast(2) saturate(0)" },
        { opacity: 1, filter: "contrast(1.4) saturate(1.6)", offset: 0.4 },
        { opacity: 1, filter: "contrast(1) saturate(1)" },
      ],
      duration: 520,
      easing: "steps(9, end)",
    },
    exit: {
      move: [{ transform: still }, { transform: "translateX(10%) skewX(-25deg) scaleY(0.3)" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 260,
      easing: "steps(5, end)",
    },
  },
  "word-float": {
    unit: "word",
    enter: {
      move: [{ transform: "translateY(45%) rotate(calc($r * 6deg))" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "blur(6px)" },
        { opacity: 1, filter: "blur(0)" },
      ],
      duration: 1100,
      easing: "cubic-bezier(.2,.8,.2,1)",
      step: 120,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(-60%) rotate(calc($r * 8deg))" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(8px)" },
      ],
      duration: 700,
      easing: "cubic-bezier(.4,0,.7,.4)",
      step: 50,
      order: "random",
    },
  },
  "flicker-serif": {
    unit: "word",
    enter: {
      paint: [
        { opacity: 0, filter: "sepia(1) brightness(1.6)" },
        { opacity: 0.8, offset: 0.15 },
        { opacity: 0.2, offset: 0.25 },
        { opacity: 1, offset: 0.4 },
        { opacity: 0.6, offset: 0.55 },
        { opacity: 1, filter: "sepia(0) brightness(1)" },
      ],
      duration: 700,
      easing: LINEAR,
      step: 70,
    },
    exit: {
      paint: [{ opacity: 1 }, { opacity: 0.3, offset: 0.3 }, { opacity: 0.8, offset: 0.5 }, { opacity: 0 }],
      duration: 320,
      easing: LINEAR,
      step: 20,
      order: "random",
    },
  },
  "red-sparkle": {
    unit: "word",
    enter: {
      move: [
        { transform: "scale(0.4) rotate(calc($r * 12deg))" },
        { transform: "scale(1.1)", offset: 0.6 },
        { transform: still },
      ],
      paint: [
        { opacity: 0, filter: "brightness(4) blur(4px)" },
        { opacity: 1, filter: "brightness(2.2) blur(0)", offset: 0.4 },
        { opacity: 1, filter: "brightness(1)" },
      ],
      duration: 540,
      easing: SOFT,
      step: 60,
      order: "random",
    },
    exit: {
      move: [{ transform: still }, { transform: "scale(0.6)" }],
      paint: [
        { opacity: 1, filter: "brightness(1) blur(0)" },
        { opacity: 0, filter: "brightness(3) blur(6px)" },
      ],
      duration: 320,
      easing: FALL,
      step: 18,
      order: "random",
    },
  },
  "wide-stack": {
    unit: "word",
    enter: {
      move: [{ transform: "translateX(20%)" }, { transform: still }],
      paint: [
        { opacity: 0, letterSpacing: "0.9em" },
        { opacity: 1, letterSpacing: "normal" },
      ],
      duration: 620,
      easing: SOFT,
      step: 60,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateX(-20%)" }],
      paint: [
        { opacity: 1, letterSpacing: "normal" },
        { opacity: 0, letterSpacing: "0.9em" },
      ],
      duration: 360,
      easing: FALL,
      step: 20,
    },
  },
  "negative-stack": {
    unit: "word",
    enter: {
      move: [{ transform: "translateX(-25%)" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "invert(1)" },
        { opacity: 1, filter: "invert(1)", offset: 0.45 },
        { opacity: 1, filter: "invert(0)" },
      ],
      duration: 560,
      easing: "cubic-bezier(.7,0,.2,1)",
      step: 60,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateX(25%)" }],
      paint: [
        { opacity: 1, filter: "invert(0)" },
        { opacity: 1, filter: "invert(1)", offset: 0.4 },
        { opacity: 0, filter: "invert(1)" },
      ],
      duration: 340,
      easing: FALL,
      step: 20,
    },
  },
  "word-pile": {
    unit: "word",
    enter: {
      move: [
        { transform: "translateY(-220%) rotate(calc($r * 45deg))" },
        { transform: "translateY(6%) rotate(calc($r * 6deg))", offset: 0.6 },
        { transform: "translateY(-8%) rotate(calc($r * 3deg))", offset: 0.75 },
        { transform: still },
      ],
      paint: [{ opacity: 0 }, { opacity: 1, offset: 0.2 }, { opacity: 1 }],
      duration: 760,
      easing: "cubic-bezier(.5,0,.5,1)",
      step: 90,
      order: "random",
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(260%) rotate(calc($r * 60deg))" }],
      paint: [{ opacity: 1 }, { opacity: 1, offset: 0.7 }, { opacity: 0 }],
      duration: 620,
      easing: FALL,
      step: 30,
      order: "random",
    },
  },
  "lyric-scroll": {
    unit: "line",
    enter: {
      move: [{ transform: "translateY(90%)" }, { transform: still }],
      paint: [{ opacity: 0 }, { opacity: 1 }],
      duration: 640,
      easing: "cubic-bezier(.25,.8,.25,1)",
    },
    exit: {
      move: [{ transform: still }, { transform: "translateY(-90%)" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 640,
      easing: "cubic-bezier(.25,.8,.25,1)",
    },
  },
  "tall-white": {
    unit: "letter",
    enter: {
      move: [{ transform: "scaleY(0)" }, { transform: "scaleY(1.2)", offset: 0.6 }, { transform: still }],
      paint: [{ opacity: 0 }, { opacity: 1, offset: 0.2 }, { opacity: 1 }],
      duration: 520,
      easing: SOFT,
      step: 24,
      order: "middle",
    },
    exit: {
      move: [{ transform: still }, { transform: "scaleY(0)" }],
      paint: [{ opacity: 1 }, { opacity: 0 }],
      duration: 300,
      easing: FALL,
      step: 10,
      order: "middle",
    },
  },
  "motion-blur": {
    unit: "word",
    enter: {
      move: [{ transform: "translateX(-90px) scaleX(1.5)" }, { transform: still }],
      paint: [
        { opacity: 0, filter: "blur(14px)" },
        { opacity: 1, filter: "blur(0)" },
      ],
      duration: 420,
      easing: "cubic-bezier(.1,.9,.2,1)",
      step: 45,
    },
    exit: {
      move: [{ transform: still }, { transform: "translateX(90px) scaleX(1.5)" }],
      paint: [
        { opacity: 1, filter: "blur(0)" },
        { opacity: 0, filter: "blur(14px)" },
      ],
      duration: 260,
      easing: FALL,
      step: 15,
    },
  },
};
