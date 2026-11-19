export type Frames = Keyframe[];

export const enterPresets: Record<string, Frames> = {
  fade: [{ opacity: 0 }, { opacity: 1 }],
  rise: [
    { opacity: 0, transform: "translateY(48px)" },
    { opacity: 1, transform: "translateY(0)" },
  ],
  drop: [
    { opacity: 0, transform: "translateY(-64px)" },
    { opacity: 1, transform: "translateY(0)" },
  ],
  zoomIn: [
    { opacity: 0, transform: "scale(0.6)" },
    { opacity: 1, transform: "scale(1)" },
  ],
  zoomOut: [
    { opacity: 0, transform: "scale(1.6)" },
    { opacity: 1, transform: "scale(1)" },
  ],
  blurIn: [
    { opacity: 0, filter: "blur(18px)" },
    { opacity: 1, filter: "blur(0)" },
  ],
  slideLeft: [
    { opacity: 0, transform: "translateX(120px)" },
    { opacity: 1, transform: "translateX(0)" },
  ],
  slideRight: [
    { opacity: 0, transform: "translateX(-120px)" },
    { opacity: 1, transform: "translateX(0)" },
  ],
  flip: [
    { opacity: 0, transform: "perspective(600px) rotateX(-80deg)" },
    { opacity: 1, transform: "perspective(600px) rotateX(0)" },
  ],
  rubber: [
    { opacity: 0, transform: "scale(0.3, 1.6)" },
    { opacity: 1, transform: "scale(1.2, 0.85)", offset: 0.5 },
    { opacity: 1, transform: "scale(0.95, 1.05)", offset: 0.75 },
    { opacity: 1, transform: "scale(1, 1)" },
  ],
  stretch: [
    { opacity: 0, transform: "scaleY(2.6) translateY(40px)" },
    { opacity: 1, transform: "scaleY(1) translateY(0)" },
  ],
  flicker: [
    { opacity: 0 },
    { opacity: 1, offset: 0.1 },
    { opacity: 0.1, offset: 0.2 },
    { opacity: 1, offset: 0.35 },
    { opacity: 0.3, offset: 0.5 },
    { opacity: 1 },
  ],
  glitch: [
    { opacity: 0, transform: "translateX(-24px) skewX(18deg)" },
    { opacity: 1, transform: "translateX(18px) skewX(-12deg)", offset: 0.3 },
    { opacity: 1, transform: "translateX(-8px) skewX(6deg)", offset: 0.6 },
    { opacity: 1, transform: "translateX(0) skewX(0)" },
  ],
  swipe: [
    { clipPath: "inset(0 100% 0 0)", opacity: 1 },
    { clipPath: "inset(0 0 0 0)", opacity: 1 },
  ],
  wipeDown: [
    { clipPath: "inset(0 0 100% 0)", opacity: 1 },
    { clipPath: "inset(0 0 0 0)", opacity: 1 },
  ],
  rotateIn: [
    { opacity: 0, transform: "rotate(-14deg) scale(0.8)" },
    { opacity: 1, transform: "rotate(0) scale(1)" },
  ],
  pop: [
    { opacity: 0, transform: "scale(0.2)" },
    { opacity: 1, transform: "scale(1.18)", offset: 0.6 },
    { opacity: 1, transform: "scale(1)" },
  ],
  scatter: [
    { opacity: 0, letterSpacing: "0.6em", filter: "blur(10px)" },
    { opacity: 1, letterSpacing: "0.04em", filter: "blur(0)" },
  ],
  sway: [
    { opacity: 0, transform: "rotate(-5deg) translateY(30px)" },
    { opacity: 1, transform: "rotate(3deg) translateY(0)", offset: 0.6 },
    { opacity: 1, transform: "rotate(0) translateY(0)" },
  ],
};

export const exitPresets: Record<string, Frames> = {
  fade: [{ opacity: 1 }, { opacity: 0 }],
  rise: [
    { opacity: 1, transform: "translateY(0)" },
    { opacity: 0, transform: "translateY(-48px)" },
  ],
  drop: [
    { opacity: 1, transform: "translateY(0)" },
    { opacity: 0, transform: "translateY(48px)" },
  ],
  shrink: [
    { opacity: 1, transform: "scale(1)" },
    { opacity: 0, transform: "scale(0.7)" },
  ],
  grow: [
    { opacity: 1, transform: "scale(1)" },
    { opacity: 0, transform: "scale(1.5)" },
  ],
  blur: [
    { opacity: 1, filter: "blur(0)" },
    { opacity: 0, filter: "blur(16px)" },
  ],
  slideOut: [
    { opacity: 1, transform: "translateX(0)" },
    { opacity: 0, transform: "translateX(-120px)" },
  ],
};
