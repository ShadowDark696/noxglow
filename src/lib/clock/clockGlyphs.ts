export interface Glyph {
  width: number;
  paths: string[];
  dots?: { x: number; y: number }[];
}

const DIGIT_WIDTH = 30;

const digits: Record<string, string> = {
  "0": "M4 15A11 11 0 0 1 26 15V85A11 11 0 0 1 4 85Z",
  "1": "M8 14L17 4V96",
  "2": "M4 15A11 11 0 0 1 26 15C26 32 20 46 4 96H26",
  "3": "M4 15A11 11 0 0 1 26 15V36A11 11 0 0 1 15 47H12M15 47A11 11 0 0 1 26 58V85A11 11 0 0 1 4 85",
  "4": "M21 96V4L4 68H27",
  "5": "M25 4H6L4 46Q9 40 15 40A11 11 0 0 1 26 51V85A11 11 0 0 1 4 85",
  "6": "M24 8Q20 4 15 4A11 11 0 0 0 4 15V85A11 11 0 0 0 26 85V62A11 11 0 0 0 4 62",
  "7": "M4 4H26L10 96",
  "8": "M4 26A11 22 0 1 0 26 26A11 22 0 1 0 4 26ZM4 72A11 24 0 1 0 26 72A11 24 0 1 0 4 72Z",
  "9": "M6 92Q10 96 15 96A11 11 0 0 0 26 85V15A11 11 0 0 0 4 15V38A11 11 0 0 0 26 38",
};

export const GLYPH_GAP = 4;

export function glyphFor(character: string): Glyph {
  const path = digits[character];
  if (path) return { width: DIGIT_WIDTH, paths: [path] };
  if (character === ":")
    return {
      width: 10,
      paths: [],
      dots: [
        { x: 5, y: 37 },
        { x: 5, y: 66 },
      ],
    };
  return { width: 12, paths: [] };
}
