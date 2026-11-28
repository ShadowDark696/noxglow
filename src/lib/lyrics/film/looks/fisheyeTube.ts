import { glow } from "../glow";
import {
  easeOutQuad,
  fitFont,
  groupAt,
  groupWords,
  paint,
  tween,
  upper,
  type FilmLook,
  type FilmWord,
} from "../kit";
import { fisheye, lensScale, screen, worn } from "../worn";

const heavy = (px: number) => `800 ${px}px Montserrat`;
const HOT = "#d22c5c";
const TOWER = 5;
const LENS_SIZE = 0.94;
const tape = worn({ blur: 0.62, sharpen: 0.61, chromatic: 0.25, filter: 0.23, color: 0.14 });

function joinShort(words: FilmWord[]): FilmWord[][] {
  const rows: FilmWord[][] = [];
  for (const word of words) {
    if (word.text.length === 1 && rows.length) rows[rows.length - 1]!.push(word);
    else rows.push([word]);
  }
  return rows;
}

export const fisheyeTube: FilmLook = {
  id: "fisheye-tube",
  name: "Fisheye Tube",
  fonts: [heavy(100)],
  effects: [
    fisheye({ distortion: 1, filter: 1, range: 0.5, size: LENS_SIZE }),
    (kit, input, frame) => tape(kit, input, { ...frame, time: frame.time + 1 / 30 }),
    screen({ bend: 1, frame: 0.94, lines: 0.88 }),
    glow(0.15, 0.4),
  ],
  draw: (frame) => {
    const context = frame.context;
    const group = groupAt(groupWords(frame.lines, 5), frame.time);
    if (!group) return;
    const rows = joinShort(group.words);
    const spare = TOWER - Math.min(rows.length, TOWER);
    const lift = spare % 2 === 0 ? spare / 2 : Math.floor(spare / 2) + (frame.rand(group.key) > 0.75 ? 1 : 0);
    const zoom = lensScale(frame.width / frame.height, LENS_SIZE) / lensScale(1, LENS_SIZE);
    const pitch = 0.0466 * zoom * frame.unit * frame.size;
    const base = 0.0585 * zoom * frame.unit * frame.size;
    rows.slice(0, TOWER).forEach((row, at) => {
      const said = row.filter((word) => frame.time >= word.start);
      if (!said.length) return;
      const text = upper(row.map((word) => word.text).join(" "));
      const px = fitFont(context, text, heavy, base, 0.285 * zoom * frame.width);
      const y = frame.height / 2 + (lift + at - (TOWER - 1) / 2) * pitch;
      paint(context, text, frame.width / 2, y, {
        font: heavy(px),
        color: HOT,
        alpha: tween(frame.time - said[0]!.start, 0.1, 0, 1, easeOutQuad),
        scaleX: 0.8,
      });
    });
  },
};
