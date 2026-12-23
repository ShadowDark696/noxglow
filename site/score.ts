import type { Name } from "./timbres";

export type Note = readonly [tone: Name, note: number, loud: number, late?: number];

export interface Scene {
  root: number;
  tune: readonly number[];
  beat: readonly (readonly [tone: Name, loud: number])[];
  word: Name;
  touch: Name;
  flow: readonly [low: number, reach: number, loud: number];
  mix: { arrival: number; beat: number; word: number };
  arrivals: readonly (readonly Note[])[];
}

export const PRESENCE: Record<Name, number> = {
  bell: 1.8,
  tick: 2.8,
  star: 3,
  tine: 2.5,
  wood: 3,
  coin: 2,
  gong: 2.2,
  drop: 3,
  bubble: 2.2,
  thump: 1.8,
  neon: 2.5,
  voice: 2.8,
  breath: 1.8,
  flick: 1.6,
};

const SCALE = [0, 2, 4, 7, 9];

export function step(index: number, root: number): number {
  const octave = Math.floor(index / SCALE.length);
  return root + octave * 12 + (SCALE[index - octave * SCALE.length] ?? 0);
}

export const SCENES: readonly Scene[] = [
  {
    root: 67,
    tune: [0, 2, 4, 5, 4, 7, 5, 2],
    beat: [
      ["drop", 0.16],
      ["tick", 0.07],
      ["bubble", 0.13],
      ["tick", 0.06],
    ],
    word: "drop",
    touch: "bell",
    flow: [190, 620, 1],
    mix: { arrival: 1, beat: 0.65, word: 1.2 },
    arrivals: [
      [
        ["thump", 36, 0.5],
        ["bell", 60, 0.16, 0.03],
        ["bell", 67, 0.16, 0.08],
        ["bell", 72, 0.15, 0.13],
        ["bell", 79, 0.12, 0.18],
      ],
      [
        ["gong", 48, 0.22],
        ["bell", 84, 0.1, 0.05],
        ["bell", 76, 0.13, 0.15],
        ["bell", 67, 0.16, 0.25],
      ],
    ],
  },
  {
    root: 60,
    tune: [0, 3, 0, 5, 2, 3, 7, 5],
    beat: [
      ["neon", 0.12],
      ["tick", 0.05],
      ["neon", 0.08],
      ["star", 0.05],
    ],
    word: "neon",
    touch: "neon",
    flow: [120, 380, 1.3],
    mix: { arrival: 0.95, beat: 0.75, word: 0.8 },
    arrivals: [
      [
        ["thump", 33, 0.5],
        ["neon", 45, 0.24, 0.02],
        ["neon", 57, 0.2, 0.09],
        ["neon", 64, 0.17, 0.16],
        ["neon", 72, 0.13, 0.23],
        ["star", 88, 0.07, 0.34],
      ],
      [
        ["neon", 72, 0.13],
        ["neon", 64, 0.16, 0.07],
        ["neon", 57, 0.2, 0.14],
        ["neon", 45, 0.26, 0.21],
        ["thump", 33, 0.5, 0.21],
      ],
    ],
  },
  {
    root: 60,
    tune: [2, 3, 5, 4, 2, 0, 3, 5],
    beat: [
      ["voice", 0.1],
      ["breath", 0.035],
      ["star", 0.05],
      ["breath", 0.03],
    ],
    word: "voice",
    touch: "voice",
    flow: [320, 900, 0.75],
    mix: { arrival: 1, beat: 1, word: 0.65 },
    arrivals: [
      [
        ["breath", 72, 0.09],
        ["voice", 53, 0.17, 0.1],
        ["voice", 60, 0.17, 0.2],
        ["voice", 64, 0.15, 0.3],
        ["voice", 69, 0.13, 0.4],
        ["thump", 41, 0.35, 0.1],
      ],
      [
        ["breath", 76, 0.09],
        ["voice", 69, 0.15, 0.08],
        ["voice", 60, 0.17, 0.2],
        ["voice", 65, 0.15, 0.32],
        ["bell", 81, 0.07, 0.42],
      ],
    ],
  },
  {
    root: 67,
    tune: [0, 4, 2, 5, 3, 7, 5, 9, 7, 4, 8, 10],
    beat: [
      ["wood", 0.12],
      ["flick", 0.05],
    ],
    word: "wood",
    touch: "tine",
    flow: [240, 500, 0.8],
    mix: { arrival: 0.95, beat: 0.9, word: 1.2 },
    arrivals: [
      [
        ["flick", 72, 0.1],
        ["wood", 55, 0.24, 0.03],
        ["tine", 67, 0.18, 0.08],
        ["tine", 71, 0.17, 0.17],
        ["tine", 74, 0.16, 0.26],
        ["tine", 79, 0.15, 0.35],
      ],
      [
        ["wood", 62, 0.2],
        ["wood", 67, 0.2, 0.09],
        ["tine", 74, 0.17, 0.18],
        ["tine", 67, 0.18, 0.27],
        ["tine", 83, 0.11, 0.36],
      ],
    ],
  },
  {
    root: 72,
    tune: [7, 4, 9, 5, 2, 8, 3, 6],
    beat: [
      ["star", 0.08],
      ["bubble", 0.1],
      ["star", 0.06],
      ["star", 0.05],
    ],
    word: "star",
    touch: "bubble",
    flow: [420, 1100, 0.6],
    mix: { arrival: 1.4, beat: 0.8, word: 0.6 },
    arrivals: [
      [
        ["gong", 48, 0.2],
        ["star", 96, 0.07, 0.02],
        ["star", 91, 0.07, 0.07],
        ["star", 100, 0.05, 0.13],
        ["star", 88, 0.08, 0.18],
        ["star", 84, 0.08, 0.26],
        ["star", 93, 0.06, 0.36],
        ["bubble", 72, 0.12, 0.3],
      ],
      [
        ["bubble", 60, 0.15],
        ["bubble", 67, 0.15, 0.08],
        ["bubble", 72, 0.14, 0.15],
        ["bubble", 79, 0.12, 0.21],
        ["star", 91, 0.08, 0.28],
        ["star", 96, 0.06, 0.35],
        ["gong", 52, 0.16],
      ],
    ],
  },
  {
    root: 74,
    tune: [5, 5, 7, 5, 9, 7, 5, 10],
    beat: [
      ["coin", 0.05],
      ["wood", 0.09],
      ["coin", 0.035],
      ["flick", 0.04],
    ],
    word: "coin",
    touch: "coin",
    flow: [260, 700, 0.7],
    mix: { arrival: 1.6, beat: 1, word: 0.8 },
    arrivals: [
      [
        ["thump", 36, 0.45],
        ["coin", 83, 0.12, 0.02],
        ["coin", 88, 0.13, 0.11],
        ["tine", 76, 0.1, 0.11],
      ],
      [
        ["coin", 88, 0.09],
        ["coin", 91, 0.08, 0.1],
        ["coin", 86, 0.08, 0.17],
        ["coin", 91, 0.06, 0.22],
        ["coin", 88, 0.05, 0.255],
        ["wood", 60, 0.16, 0.3],
      ],
    ],
  },
  {
    root: 60,
    tune: [0, 2, 4, 5, 7, 9, 7, 12],
    beat: [
      ["bell", 0.07],
      ["breath", 0.03],
      ["voice", 0.07],
      ["drop", 0.1],
    ],
    word: "bell",
    touch: "voice",
    flow: [100, 460, 1.4],
    mix: { arrival: 0.72, beat: 0.75, word: 0.45 },
    arrivals: [
      [
        ["gong", 36, 0.4],
        ["voice", 48, 0.13, 0.08],
        ["voice", 55, 0.13, 0.2],
        ["voice", 64, 0.12, 0.32],
        ["bell", 72, 0.12, 0.42],
        ["bell", 79, 0.1, 0.52],
        ["star", 91, 0.05, 0.64],
      ],
      [
        ["thump", 31, 0.5],
        ["neon", 48, 0.15, 0.02],
        ["voice", 60, 0.14, 0.12],
        ["voice", 67, 0.13, 0.24],
        ["bell", 84, 0.1, 0.36],
        ["gong", 43, 0.24, 0.02],
      ],
    ],
  },
];

export const LOGOS: readonly (readonly Note[])[] = [
  [
    ["bubble", 67, 0.16],
    ["bubble", 72, 0.15, 0.08],
    ["bubble", 79, 0.14, 0.16],
  ],
  [
    ["bell", 88, 0.11],
    ["bell", 79, 0.13, 0.1],
  ],
  [
    ["neon", 60, 0.2],
    ["neon", 72, 0.15, 0.1],
  ],
  [
    ["breath", 72, 0.07],
    ["voice", 57, 0.13, 0.03],
    ["voice", 64, 0.13, 0.15],
  ],
  [
    ["tine", 79, 0.17],
    ["tine", 76, 0.17, 0.09],
    ["tine", 84, 0.14, 0.18],
  ],
  [
    ["flick", 72, 0.1],
    ["wood", 72, 0.2, 0.05],
    ["star", 88, 0.08, 0.12],
  ],
];

export const LETTERS = [67, 72, 74, 76, 79, 84];
export const LETTER_TONES: readonly (readonly [tone: Name, loud: number])[] = [
  ["bell", 0.2],
  ["tine", 0.26],
  ["voice", 0.26],
  ["neon", 0.42],
  ["star", 0.17],
];

export type Kind = "link" | "button" | "dot" | "file" | "music";

export const HOVERS: Record<Kind, readonly (readonly Note[])[]> = {
  link: [[["tick", 84, 0.085]], [["tick", 88, 0.08]], [["drop", 79, 0.12]]],
  button: [
    [
      ["bell", 76, 0.07],
      ["bell", 83, 0.055, 0.05],
    ],
    [
      ["bell", 79, 0.07],
      ["bell", 86, 0.05, 0.05],
    ],
  ],
  dot: [[["star", 84, 0.08]]],
  file: [[["neon", 64, 0.12]], [["bell", 79, 0.08]], [["tine", 72, 0.13]]],
  music: [
    [
      ["tine", 72, 0.06],
      ["tine", 79, 0.05, 0.07],
    ],
    [
      ["tine", 76, 0.06],
      ["tine", 84, 0.045, 0.07],
    ],
  ],
};

export const PRESSES: Record<Kind, readonly Note[]> = {
  link: [
    ["thump", 43, 0.3],
    ["tick", 79, 0.18],
  ],
  button: [
    ["thump", 40, 0.36],
    ["wood", 60, 0.14],
    ["bell", 72, 0.1, 0.02],
  ],
  dot: [
    ["bubble", 67, 0.2],
    ["star", 91, 0.07, 0.07],
  ],
  file: [
    ["thump", 40, 0.36],
    ["wood", 64, 0.18],
  ],
  music: [
    ["wood", 64, 0.18],
    ["tine", 72, 0.11, 0.04],
    ["tine", 76, 0.1, 0.1],
    ["tine", 79, 0.1, 0.16],
  ],
};

export const LAUNCHES: readonly (readonly Note[])[] = [
  [
    ["neon", 48, 0.18, 0.05],
    ["tine", 72, 0.16, 0.05],
    ["tine", 76, 0.16, 0.115],
    ["bell", 79, 0.15, 0.18],
    ["bell", 84, 0.14, 0.245],
    ["star", 91, 0.08, 0.31],
  ],
  [
    ["breath", 72, 0.08, 0.04],
    ["voice", 60, 0.13, 0.06],
    ["voice", 67, 0.13, 0.14],
    ["bell", 76, 0.14, 0.22],
    ["bell", 84, 0.13, 0.3],
    ["star", 96, 0.06, 0.38],
  ],
];
