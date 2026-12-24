import type { Name } from "./timbres";

export type Note = readonly [tone: Name, note: number, loud: number, late?: number];

export interface Scene {
  root: number;
  tune: readonly number[];
  beat: readonly (readonly [tone: Name, loud: number])[];
  word: Name;
  touch: Name;
  flow: readonly [low: number, reach: number, loud: number];
  arrivals: readonly (readonly Note[])[];
}

const SCALE = [0, 2, 4, 7, 9];

export function step(index: number, root: number): number {
  const octave = Math.floor(index / SCALE.length);
  return root + octave * 12 + (SCALE[index - octave * SCALE.length] ?? 0);
}

export const SCENES: readonly Scene[] = [
  {
    root: 60,
    tune: [3, 5, 7, 6, 4, 5, 8, 7],
    beat: [
      ["harp", 0.13],
      ["tap", 0.03],
      ["harp", 0.09],
      ["tap", 0.025],
    ],
    word: "harp",
    touch: "glass",
    flow: [160, 260, 1],
    arrivals: [
      [
        ["sub", 36, 0.22],
        ["felt", 60, 0.16, 0.02],
        ["felt", 67, 0.14, 0.12],
        ["felt", 74, 0.13, 0.22],
        ["glass", 79, 0.07, 0.34],
      ],
      [
        ["felt", 57, 0.16],
        ["felt", 64, 0.14, 0.1],
        ["felt", 72, 0.13, 0.2],
        ["glass", 76, 0.07, 0.32],
      ],
    ],
  },
  {
    root: 60,
    tune: [0, 3, 5, 4, 2, 3, 7, 5],
    beat: [
      ["felt", 0.11],
      ["tap", 0.03],
      ["felt", 0.08],
      ["tap", 0.025],
    ],
    word: "felt",
    touch: "warm",
    flow: [120, 240, 1.2],
    arrivals: [
      [
        ["sub", 36, 0.26],
        ["warm", 57, 0.13],
        ["warm", 64, 0.1, 0.08],
        ["felt", 72, 0.12, 0.16],
        ["felt", 76, 0.1, 0.27],
      ],
      [
        ["sub", 36, 0.22],
        ["warm", 60, 0.13],
        ["warm", 67, 0.1, 0.08],
        ["felt", 76, 0.12, 0.16],
        ["felt", 72, 0.1, 0.27],
      ],
    ],
  },
  {
    root: 60,
    tune: [2, 3, 5, 4, 3, 5, 6, 5],
    beat: [
      ["kalimba", 0.1],
      ["tap", 0.025],
      ["harp", 0.09],
      ["tap", 0.025],
    ],
    word: "kalimba",
    touch: "flute",
    flow: [200, 300, 0.8],
    arrivals: [
      [
        ["air", 72, 0.05],
        ["warm", 57, 0.09, 0.06],
        ["flute", 64, 0.1, 0.1],
        ["flute", 67, 0.1, 0.3],
        ["flute", 72, 0.09, 0.5],
      ],
      [
        ["air", 72, 0.05],
        ["warm", 60, 0.09, 0.06],
        ["flute", 72, 0.09, 0.1],
        ["flute", 69, 0.1, 0.3],
        ["flute", 67, 0.1, 0.5],
      ],
    ],
  },
  {
    root: 60,
    tune: [0, 3, 2, 5, 4, 7, 5, 8, 7, 4, 6, 5],
    beat: [
      ["marimba", 0.13],
      ["tap", 0.03],
    ],
    word: "marimba",
    touch: "kalimba",
    flow: [160, 260, 0.8],
    arrivals: [
      [
        ["sub", 36, 0.2],
        ["marimba", 60, 0.18],
        ["marimba", 67, 0.15, 0.09],
        ["marimba", 72, 0.14, 0.18],
        ["kalimba", 76, 0.12, 0.27],
        ["kalimba", 79, 0.1, 0.36],
      ],
      [
        ["marimba", 57, 0.18],
        ["marimba", 64, 0.15, 0.09],
        ["marimba", 69, 0.14, 0.18],
        ["kalimba", 76, 0.12, 0.27],
        ["kalimba", 72, 0.1, 0.36],
      ],
    ],
  },
  {
    root: 72,
    tune: [0, 3, 1, 4, 2, 5, 3, 1],
    beat: [
      ["glass", 0.06],
      ["tap", 0.025],
      ["kalimba", 0.07],
      ["tap", 0.02],
    ],
    word: "glass",
    touch: "harp",
    flow: [240, 320, 0.7],
    arrivals: [
      [
        ["warm", 60, 0.09],
        ["harp", 64, 0.13, 0.04],
        ["harp", 67, 0.13, 0.11],
        ["harp", 72, 0.12, 0.18],
        ["harp", 76, 0.11, 0.25],
        ["harp", 79, 0.1, 0.32],
        ["glass", 84, 0.05, 0.42],
      ],
      [
        ["warm", 57, 0.09],
        ["harp", 79, 0.11, 0.04],
        ["harp", 76, 0.12, 0.11],
        ["harp", 72, 0.12, 0.18],
        ["harp", 69, 0.13, 0.25],
        ["harp", 64, 0.13, 0.32],
        ["glass", 81, 0.05, 0.42],
      ],
    ],
  },
  {
    root: 72,
    tune: [2, 3, 5, 3, 4, 2, 3, 1],
    beat: [
      ["box", 0.06],
      ["tap", 0.03],
      ["box", 0.045],
      ["tap", 0.025],
    ],
    word: "box",
    touch: "box",
    flow: [200, 280, 0.7],
    arrivals: [
      [
        ["sub", 36, 0.2],
        ["box", 79, 0.09, 0.02],
        ["box", 84, 0.1, 0.12],
        ["felt", 64, 0.12, 0.12],
      ],
      [
        ["sub", 36, 0.2],
        ["box", 76, 0.09, 0.02],
        ["box", 79, 0.09, 0.11],
        ["box", 84, 0.08, 0.2],
        ["felt", 60, 0.12, 0.2],
      ],
    ],
  },
  {
    root: 60,
    tune: [0, 2, 3, 5, 7, 8, 7, 5],
    beat: [
      ["felt", 0.1],
      ["tap", 0.025],
      ["glass", 0.055],
      ["tap", 0.02],
    ],
    word: "felt",
    touch: "warm",
    flow: [120, 240, 1.2],
    arrivals: [
      [
        ["sub", 36, 0.26],
        ["warm", 48, 0.11],
        ["warm", 60, 0.09, 0.06],
        ["felt", 64, 0.13, 0.12],
        ["felt", 67, 0.12, 0.22],
        ["felt", 72, 0.12, 0.32],
        ["glass", 79, 0.07, 0.44],
        ["glass", 84, 0.05, 0.56],
      ],
      [
        ["sub", 36, 0.24],
        ["warm", 57, 0.11],
        ["felt", 72, 0.12, 0.08],
        ["felt", 67, 0.12, 0.18],
        ["felt", 76, 0.12, 0.28],
        ["glass", 84, 0.06, 0.4],
      ],
    ],
  },
];

export const LOGOS: readonly (readonly Note[])[] = [
  [
    ["harp", 67, 0.14],
    ["harp", 72, 0.13, 0.08],
    ["harp", 76, 0.12, 0.16],
  ],
  [
    ["glass", 79, 0.08],
    ["glass", 76, 0.08, 0.11],
  ],
  [
    ["marimba", 60, 0.16],
    ["marimba", 72, 0.13, 0.09],
  ],
  [
    ["warm", 57, 0.08],
    ["flute", 69, 0.09, 0.05],
  ],
  [
    ["kalimba", 76, 0.12],
    ["kalimba", 72, 0.12, 0.09],
    ["kalimba", 79, 0.11, 0.18],
  ],
  [
    ["felt", 64, 0.13],
    ["felt", 67, 0.13, 0.08],
    ["felt", 74, 0.12, 0.16],
  ],
];

export const LETTERS = [60, 64, 67, 69, 72, 76];
export const LETTER_TONES: readonly (readonly [tone: Name, loud: number])[] = [
  ["felt", 0.18],
  ["harp", 0.18],
  ["kalimba", 0.15],
  ["glass", 0.1],
  ["marimba", 0.18],
];

export type Kind = "link" | "button" | "dot" | "file" | "music";

export const HOVERS: Record<Kind, readonly (readonly Note[])[]> = {
  link: [[["harp", 72, 0.07]], [["harp", 76, 0.07]], [["harp", 79, 0.065]]],
  button: [
    [
      ["felt", 67, 0.06],
      ["felt", 72, 0.05, 0.06],
    ],
    [
      ["felt", 69, 0.06],
      ["felt", 76, 0.05, 0.06],
    ],
  ],
  dot: [[["kalimba", 72, 0.07]]],
  file: [[["felt", 60, 0.1]], [["felt", 64, 0.1]], [["felt", 67, 0.1]]],
  music: [
    [
      ["kalimba", 72, 0.06],
      ["kalimba", 76, 0.055, 0.07],
    ],
    [
      ["kalimba", 74, 0.06],
      ["kalimba", 79, 0.055, 0.07],
    ],
  ],
};

export const PRESSES: Record<Kind, readonly Note[]> = {
  link: [
    ["tap", 67, 0.12],
    ["harp", 67, 0.09, 0.01],
  ],
  button: [
    ["sub", 36, 0.18],
    ["tap", 64, 0.12],
    ["felt", 60, 0.12, 0.01],
    ["felt", 67, 0.1, 0.05],
  ],
  dot: [
    ["tap", 69, 0.1],
    ["kalimba", 72, 0.1, 0.01],
  ],
  file: [
    ["sub", 36, 0.18],
    ["tap", 64, 0.12],
  ],
  music: [
    ["tap", 67, 0.12],
    ["kalimba", 72, 0.09, 0.03],
    ["kalimba", 76, 0.09, 0.1],
    ["kalimba", 79, 0.08, 0.17],
  ],
};

export const LAUNCHES: readonly (readonly Note[])[] = [
  [
    ["warm", 60, 0.1, 0.05],
    ["felt", 67, 0.13, 0.08],
    ["felt", 72, 0.12, 0.17],
    ["felt", 76, 0.12, 0.26],
    ["glass", 84, 0.07, 0.38],
  ],
  [
    ["warm", 57, 0.1, 0.05],
    ["harp", 64, 0.14, 0.08],
    ["harp", 69, 0.13, 0.16],
    ["harp", 76, 0.12, 0.24],
    ["glass", 81, 0.07, 0.36],
  ],
];
