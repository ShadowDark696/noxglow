import { beats, current, ramp, remember, scaled, since, type Beat } from "../drift";
import { fitFont, paint, upper, type FilmFrame, type FilmLook } from "../kit";
import { stageLight } from "../stage";

const plain = (px: number) => `600 ${px}px "Roboto Condensed"`;
const serif = (px: number) => `${px}px "DM Serif Display"`;
const RED = "#ad0000";
const PLAIN_SIZE = 70;
const STRIPS = 14;

const beatsOf = remember((lines) => beats(lines, 10));

function shredded(frame: FilmFrame, beat: Beat, text: string, px: number): void {
  const context = frame.context;
  const band = (px * 0.9) / STRIPS;
  for (let strip = 0; strip < STRIPS; strip++) {
    context.save();
    context.beginPath();
    context.rect(-frame.width, -px * 0.37 + strip * band, frame.width * 2, band);
    context.clip();
    const shift =
      (frame.rand(`strip${beat.key}:${strip}:${Math.round(frame.time * 30)}`) - 0.5) * scaled(frame, 12);
    paint(context, text, shift, px * 0.085, { font: plain(px), color: "#fff", alpha: 0.85 });
    context.restore();
  }
}

function plainWord(frame: FilmFrame, beat: Beat): void {
  const context = frame.context;
  const text = upper(beat.text);
  const px = fitFont(context, text, plain, scaled(frame, PLAIN_SIZE), frame.width * 0.84);
  const alpha = ramp(frame.time - beat.start, 0.066, 0.4, 1);
  if (beat.end - frame.time < 0.05 && beat.end - beat.start > 0.15) shredded(frame, beat, text, px);
  else paint(context, text, 0, px * 0.085, { font: plain(px), color: "#fff", alpha });
}

function redWord(frame: FilmFrame, beat: Beat): void {
  const context = frame.context;
  const text = upper(beat.text);
  const px = fitFont(context, text, serif, scaled(frame, 134), frame.width * 0.8);
  paint(context, text, 0, 0, {
    font: serif(px),
    color: RED,
    scaleY: 1.08,
    stroke: { color: RED, width: scaled(frame, 1.5) },
  });
}

function wallWord(frame: FilmFrame, beat: Beat): void {
  const context = frame.context;
  const text = upper(beat.text);
  const room = frame.width * 0.8;
  const px = Math.min(fitFont(context, text, serif, frame.height, room), frame.height * 0.5);
  context.font = serif(px);
  const stretch = room / context.measureText(text).width;
  const tall = Math.min(scaled(frame, 186) / (px * 0.66), 1.7);
  paint(context, text, 0, 0, {
    font: serif(px),
    color: RED,
    scaleX: stretch,
    scaleY: tall,
    stroke: { color: RED, width: scaled(frame, 1) },
  });
  if (frame.time - beat.start >= 0.03) plainWord(frame, beat);
}

function echoWord(frame: FilmFrame, beat: Beat): void {
  const context = frame.context;
  const text = upper(beat.text);
  const px = fitFont(context, text, serif, scaled(frame, 84), frame.width * 0.84);
  const open = since(frame.time, beat.start, 0.07);
  const gap = scaled(frame, 65 + 18 * (1 - open));
  for (const row of [-1, 0, 1]) {
    paint(context, text, 0, row * gap, {
      font: serif(px),
      color: RED,
      alpha: row === 0 ? 1 : Math.min(open * 2, 1),
      scaleY: row === 0 ? 1 : 0.5 + 0.5 * open,
      stroke: { color: RED, width: scaled(frame, 0.6) },
    });
  }
}

export const redStage: FilmLook = {
  id: "red-stage",
  name: "Red Stage",
  fonts: [plain(100), serif(100)],
  effects: [stageLight(0.2, 0.07)],
  draw: (frame) => {
    const beat = current(beatsOf(frame), frame.time);
    if (!beat) return;
    const context = frame.context;
    context.save();
    context.translate(frame.width / 2, frame.height / 2);
    if (!beat.last) plainWord(frame, beat);
    else if (beat.group.length <= 3) wallWord(frame, beat);
    else if (beat.line % 4 === 1) echoWord(frame, beat);
    else redWord(frame, beat);
    context.restore();
  },
};
