import { glow } from "../glow";
import { fitFont, paint, upper, type FilmFrame, type FilmLine, type FilmLook } from "../kit";
import { aperture, bulge, soften, torn } from "../tube";

const PINK = "#e451ab";
const TRAIL = 8;
const STEP = 1 / 60;
const tall = (px: number) => `400 ${px}px Anton`;
const narrow = (px: number) => `500 ${px}px Oswald`;
const FACES = [
  { font: tall, cap: 0.86, wide: 1.13, room: 0.86 },
  { font: narrow, cap: 0.81, wide: 0.98, room: 0.8 },
  { font: tall, cap: 0.86, wide: 1.13, room: 0.86 },
];

function spoken(lines: FilmLine[], time: number) {
  let before = 0;
  for (const line of lines) {
    if (time >= line.start && time < line.end) {
      for (let at = line.words.length - 1; at >= 0; at--) {
        if (time >= line.words[at]!.start) return { word: line.words[at]!, order: before + at };
      }
    }
    before += line.words.length;
  }
  return undefined;
}

function word(frame: FilmFrame, time: number): void {
  const found = spoken(frame.lines, time);
  if (!found) return;
  const context = frame.context;
  const face = FACES[found.order % FACES.length]!;
  const text = upper(found.word.text);
  const px = fitFont(
    context,
    text,
    face.font,
    (0.24 * frame.unit * frame.size) / face.cap,
    (face.room * frame.width) / face.wide,
  );
  paint(context, text, frame.width * 0.5, frame.height * 0.512, {
    font: face.font(px),
    color: PINK,
    scaleX: face.wide,
  });
}

export const crt: FilmLook = {
  id: "crt",
  name: "CRT",
  fonts: [tall(100), narrow(100)],
  effects: [
    soften(0.0014),
    torn({ tear: 0.008, split: 0.002, shift: 0.0235 }),
    glow(1.5, 0.2, [1, 0.72, 1]),
    bulge(0.2),
    aperture(0.9),
  ],
  draw: (frame) => {
    const context = frame.context;
    const total = (TRAIL * (TRAIL + 1)) / 2;
    const mode = context.globalCompositeOperation;
    context.globalCompositeOperation = "lighter";
    for (let back = TRAIL - 1; back >= 0; back--) {
      context.globalAlpha = (TRAIL - back) / total;
      word(frame, frame.time - back * STEP);
    }
    context.globalAlpha = 1;
    context.globalCompositeOperation = mode;
  },
};
