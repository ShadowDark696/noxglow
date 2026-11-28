export type ShapeKind = "cover" | "glass" | "bar" | "text" | "ring" | "light" | "dot";

export interface Shape {
  kind: ShapeKind;
  x: number;
  y: number;
  w: number;
  h: number;
  tilt?: number;
}

export interface DesignSketch {
  blurb: string;
  isDark?: boolean;
  shapes: Shape[];
}

function shape(kind: ShapeKind, x: number, y: number, w: number, h: number, tilt?: number): Shape {
  return tilt === undefined ? { kind, x, y, w, h } : { kind, x, y, w, h, tilt };
}

const albumsShapes: Shape[] = [
  shape("text", 40, 6, 20, 9),
  shape("text", 6, 32, 18, 3),
  shape("text", 6, 40, 15, 3),
  shape("text", 6, 48, 17, 3),
  shape("text", 6, 56, 13, 3),
  shape("cover", 30, 34, 10, 20, 18),
  shape("cover", 41, 30, 18, 28),
  shape("cover", 60, 34, 10, 20, -18),
  shape("bar", 30, 78, 40, 9),
];

export const designSketches: Record<string, DesignSketch> = {
  albums: {
    blurb: "Big clock, 3D album carousel, Continue Playing list and the control bar.",
    shapes: albumsShapes,
  },
  "albums-dark": {
    blurb: "Same as Albums with darker, smoky glass. Best on bright wallpapers.",
    isDark: true,
    shapes: albumsShapes,
  },
  arc: {
    blurb: "Loose covers, the side ones tilted, and progress as an arc of light below.",
    shapes: [
      shape("cover", 22, 26, 16, 28, 14),
      shape("cover", 41, 20, 18, 32),
      shape("cover", 62, 26, 16, 28, -14),
      shape("ring", 30, 52, 40, 40),
      shape("text", 40, 82, 20, 4),
    ],
  },
  pearl: {
    blurb: "The song on top of a row of covers, a soft light trail and a thin progress line.",
    shapes: [
      shape("light", 20, 30, 60, 30),
      shape("text", 34, 22, 32, 6),
      shape("cover", 20, 44, 12, 18),
      shape("cover", 34, 44, 12, 18),
      shape("cover", 48, 44, 12, 18),
      shape("cover", 62, 44, 12, 18),
      shape("text", 20, 72, 60, 1.5),
      shape("dot", 44, 80, 4, 6),
      shape("dot", 52, 80, 4, 6),
    ],
  },
  dial: {
    blurb: "A big disc with a silver ring around the cover, albums stacked to the side.",
    shapes: [
      shape("ring", 16, 14, 40, 64),
      shape("cover", 26, 30, 20, 32),
      shape("cover", 66, 18, 12, 18),
      shape("cover", 66, 40, 12, 18),
      shape("cover", 66, 62, 12, 18),
    ],
  },
  studio: {
    blurb: "Three covers in front of a round light, with your playlist right next to it.",
    shapes: [
      shape("light", 22, 12, 36, 60),
      shape("cover", 18, 40, 14, 22),
      shape("cover", 33, 34, 16, 26),
      shape("cover", 50, 40, 14, 22),
      shape("glass", 70, 14, 24, 70),
      shape("text", 73, 24, 17, 3),
      shape("text", 73, 34, 14, 3),
      shape("text", 73, 44, 16, 3),
    ],
  },
  spotlight: {
    blurb: "The song as a page headline with a big cover and the albums in tiles.",
    shapes: [
      shape("text", 6, 18, 44, 12),
      shape("text", 6, 34, 28, 4),
      shape("cover", 58, 10, 34, 52),
      shape("cover", 6, 66, 12, 20),
      shape("cover", 20, 66, 12, 20),
      shape("cover", 34, 66, 12, 20),
    ],
  },
  vision: {
    blurb: "Frosted glass panels floating in space: library, artist and the song.",
    shapes: [
      shape("glass", 6, 18, 26, 60, 8),
      shape("glass", 36, 12, 28, 66),
      shape("glass", 68, 18, 26, 60, -8),
      shape("cover", 42, 20, 16, 26),
    ],
  },
  tile: {
    blurb: "A small square card with the artist photo, the song and the keys. You can drag it.",
    shapes: [
      shape("glass", 34, 12, 32, 76),
      shape("cover", 38, 16, 24, 38),
      shape("text", 38, 60, 20, 4),
      shape("dot", 40, 74, 4, 6),
      shape("dot", 48, 74, 4, 6),
      shape("dot", 56, 74, 4, 6),
    ],
  },
  showcase: {
    blurb: "A wide panel with an album wheel, the lyrics, a second video and the song.",
    shapes: [
      shape("glass", 6, 18, 88, 64),
      shape("ring", 10, 28, 24, 42),
      shape("cover", 15, 37, 14, 24),
      shape("text", 40, 32, 26, 4),
      shape("text", 40, 42, 30, 4),
      shape("text", 40, 52, 22, 4),
      shape("cover", 74, 28, 16, 44),
    ],
  },
  pocket: {
    blurb: "A tiny dark widget: cover, the words being sung and three keys. Draggable.",
    isDark: true,
    shapes: [
      shape("glass", 54, 56, 40, 30),
      shape("cover", 57, 60, 10, 18),
      shape("text", 70, 62, 20, 4),
      shape("dot", 72, 74, 3, 5),
      shape("dot", 78, 74, 3, 5),
      shape("dot", 84, 74, 3, 5),
    ],
  },
  stage: {
    blurb: "Albums layout where the lyrics take over the center of the screen.",
    shapes: [
      shape("text", 18, 26, 64, 10),
      shape("text", 26, 42, 48, 10),
      shape("text", 34, 58, 32, 6),
      shape("bar", 30, 80, 40, 9),
    ],
  },
};
