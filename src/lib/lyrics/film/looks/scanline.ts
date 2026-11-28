import { fitFont, groupAt, groupWords, paint, type FilmLook, type FilmWord } from "../kit";
import { stained, worn } from "../worn";

const quiet = (px: number) => `400 ${px}px Inter`;
const INK = "#e4e4e4";
const CROWD = 5;

function stacked(words: FilmWord[]): FilmWord[][] {
  if (words.length <= 2) return words.map((word) => [word]);
  return [...words.slice(0, -2).map((word) => [word]), words.slice(-2)];
}

const joined = (words: FilmWord[]) => words.map((word) => word.text).join(" ");

export const scanline: FilmLook = {
  id: "scanline",
  name: "Scanline",
  fonts: [quiet(100)],
  effects: [
    stained(0.0009, 0.6, 10),
    worn({ blur: 0.41, sharpen: 0.8, chromatic: 0.24, color: 0.09, filter: 0.21 }),
  ],
  draw: (frame) => {
    const context = frame.context;
    const group = groupAt(groupWords(frame.lines, CROWD), frame.time);
    if (!group) return;
    const base = 0.0485 * frame.unit * frame.size;
    const ink = { color: INK, baseline: "alphabetic" as const, spacing: 0.075 * base };
    if (group.words.length >= CROWD) {
      const text = joined(group.words);
      const px = fitFont(context, text, quiet, base, 0.86 * frame.width);
      paint(context, text, frame.width * 0.4835, frame.height * 0.497, { ...ink, font: quiet(px) });
      return;
    }
    const rows = stacked(group.words);
    const pitch = base * 1.13;
    const longest = Math.max(...rows.map((row) => joined(row).length));
    const px = fitFont(context, "x".repeat(longest), quiet, base, 0.86 * frame.width);
    const shrink = px / base;
    const top = frame.height * 0.478 - ((rows.length - 1) * pitch * shrink) / 2;
    rows.forEach((row, at) => {
      const said = row.filter((word) => frame.time >= word.start);
      if (!said.length) return;
      paint(context, joined(said), frame.width * 0.06, top + at * pitch * shrink + px * 0.36, {
        ...ink,
        font: quiet(px),
        align: "left",
      });
    });
  },
};
