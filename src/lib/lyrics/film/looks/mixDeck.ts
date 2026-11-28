import {
  beats,
  pick,
  ramp,
  remember,
  scaled,
  since,
  smear,
  swayed,
  textRows,
  type Beat,
  type Sway,
} from "../drift";
import { glow } from "../glow";
import {
  easeOutCubic,
  easeOutQuad,
  fitFont,
  paint,
  upper,
  type FilmFrame,
  type FilmLook,
  type Ink,
} from "../kit";

const chunky = (px: number) => `${px}px "Dela Gothic One"`;
const SIZE = 53;
const PITCH = 42;
const YELLOW = "#ffec00";
const GREEN = "#00e00d";
const PINK = "#ff64f0";
const DROP = 0.1;
const SWAY: Sway = {
  across: 11,
  down: 10,
  turn: 2.5,
  periodAcross: 58,
  periodDown: 120,
  peakAcross: 42,
  peakDown: 160,
  peakTurn: 70,
  x: 2,
  y: -15,
};

type Deal = "scan" | "wipe" | "slide" | "outline" | "turn" | "ending";
const DEALS: Deal[] = [
  "scan",
  "wipe",
  "slide",
  "slide",
  "outline",
  "turn",
  "slide",
  "slide",
  "scan",
  "ending",
  "turn",
  "wipe",
];

interface Hand {
  deal: Deal;
  start: number;
  end: number;
  beats: Beat[];
  key: number;
}

const hands = remember((lines) => {
  const out: Hand[] = [];
  for (const beat of beats(lines, 3)) {
    if (beat.place === 0) {
      out.push({
        deal: DEALS[out.length % DEALS.length]!,
        start: beat.start,
        end: beat.end,
        beats: [],
        key: out.length,
      });
    }
    const hand = out[out.length - 1]!;
    hand.beats.push(beat);
    hand.end = beat.end;
  }
  return out;
});

function wrap(context: CanvasRenderingContext2D, words: string[], px: number, room: number) {
  const rows: string[] = [];
  context.font = chunky(px);
  for (const word of words) {
    const last = rows[rows.length - 1];
    if (last && context.measureText(`${last} ${word}`).width <= room)
      rows[rows.length - 1] = `${last} ${word}`;
    else rows.push(word);
  }
  const size = Math.min(...rows.map((row) => fitFont(context, row, chunky, px, room)));
  context.font = chunky(size);
  const widest = Math.max(...rows.map((row) => context.measureText(row).width));
  return { rows, size, pitch: size * 0.92, widest };
}

function exit(frame: FilmFrame, hand: Hand) {
  const gone = since(frame.time, hand.end - 0.12, 0.12);
  return { rotate: gone * gone * 1.25, alpha: 1 - gone * gone * 0.7 };
}

const words = (hand: Hand) => hand.beats.map((beat) => upper(beat.text));

function scan(frame: FilmFrame, hand: Hand): void {
  const context = frame.context;
  const rows = textRows(hand.beats, 10);
  const shown = rows.filter((row) => frame.time >= row.start);
  const pitch = scaled(frame, PITCH);
  const top = -pitch * (rows.length - 1) * 0.5;
  const accent = hand.key % 4 === 2 ? YELLOW : GREEN;
  context.save();
  context.globalAlpha = ramp(frame.time - hand.start, 0.2, 0.3, 1);
  shown.forEach((row, at) => {
    const text = upper(row.text);
    const px = fitFont(context, text, chunky, scaled(frame, SIZE), frame.width * 0.84);
    paint(context, text, 0, top + at * pitch + px * DROP, {
      font: chunky(px),
      color: at === shown.length - 1 ? accent : "#fff",
    });
  });
  context.restore();
}

function wipe(frame: FilmFrame, hand: Hand): void {
  const context = frame.context;
  const block = wrap(context, words(hand), scaled(frame, SIZE), frame.width * 0.84);
  const open =
    easeOutQuad(since(frame.time, hand.start, 0.16)) * (1 - since(frame.time, hand.end - 0.07, 0.07) ** 2);
  context.save();
  context.beginPath();
  context.rect(
    -block.widest / 2 - scaled(frame, 8),
    -frame.height,
    (block.widest + scaled(frame, 16)) * open,
    frame.height * 2,
  );
  context.clip();
  block.rows.forEach((row, at) =>
    paint(context, row, 0, (at - (block.rows.length - 1) / 2) * block.pitch + block.size * DROP, {
      font: chunky(block.size),
      color: YELLOW,
    }),
  );
  context.restore();
}

function slide(frame: FilmFrame, hand: Hand): void {
  const context = frame.context;
  const block = wrap(context, words(hand), scaled(frame, SIZE), frame.width * 0.8);
  const enter = easeOutCubic(since(frame.time, hand.start, 0.13));
  const rest = Math.max(-scaled(frame, 78), -(frame.width / 2 - block.widest / 2 - scaled(frame, 6)));
  const from = -frame.width / 2 - block.widest / 2;
  const leave = exit(frame, hand);
  context.save();
  context.translate(from + (rest - from) * enter, 0);
  context.rotate(leave.rotate);
  block.rows.forEach((row, at) =>
    smear(
      context,
      row,
      0,
      (at - (block.rows.length - 1) / 2) * block.pitch + block.size * DROP,
      { font: chunky(block.size), color: YELLOW, alpha: leave.alpha },
      enter < 1 ? scaled(frame, 30) : 0,
    ),
  );
  context.restore();
}

function framed(
  frame: FilmFrame,
  hand: Hand,
  look: { color: string; stroke?: { color: string; width: number } },
  px: number,
): void {
  const context = frame.context;
  const block = wrap(context, words(hand), px, frame.width * 0.78);
  const enter = easeOutQuad(since(frame.time, hand.start, 0.07));
  const leave = exit(frame, hand);
  const ink: Ink = {
    font: chunky(block.size),
    color: look.color,
    stroke: look.stroke && { color: look.stroke.color, width: block.size * look.stroke.width },
  };
  context.save();
  context.translate(-(1 - enter) * scaled(frame, 130), 0);
  context.rotate(leave.rotate);
  context.globalAlpha = leave.alpha;
  block.rows.forEach((row, at) => {
    context.font = chunky(block.size);
    const y = (at - (block.rows.length - 1) / 2) * block.pitch + block.size * DROP;
    if (at < block.rows.length - 1)
      return paint(context, row, 0, y, { font: chunky(block.size), color: "#fff" });
    const split = row.lastIndexOf(" ") + 1;
    if (!split) return paint(context, row, 0, y, ink);
    const full = context.measureText(row).width;
    const head = row.slice(0, split);
    const headWidth = context.measureText(head).width;
    paint(context, head, -full / 2, y, { font: chunky(block.size), color: "#fff", align: "left" });
    paint(context, row.slice(split), -full / 2 + headWidth, y, { ...ink, align: "left" });
  });
  context.restore();
}

function turn(frame: FilmFrame, hand: Hand): void {
  const context = frame.context;
  const beat = [...hand.beats].reverse().find((one) => frame.time >= one.start) ?? hand.beats[0]!;
  const text = upper(beat.text);
  const px = fitFont(context, text, chunky, scaled(frame, 52), frame.width * 0.76);
  const open = easeOutQuad(since(frame.time, beat.start, 0.1));
  const gap = scaled(frame, 38);
  for (const side of [-1, 1, 0]) {
    paint(context, text, 0, side * gap * open + px * DROP, {
      font: chunky(px),
      color: "#111",
      scaleY: Math.max(open, 0.05),
      stroke: { color: side === 0 ? "#fff" : GREEN, width: px * 0.14 },
    });
  }
}

export const mixDeck: FilmLook = {
  id: "mix-deck",
  name: "Mix Deck",
  fonts: [chunky(100)],
  effects: [glow(0.33, 0.33)],
  draw: (frame) => {
    const hand = hands(frame).find((one) => frame.time >= one.start && frame.time < one.end);
    if (!hand) return;
    swayed(frame, SWAY, () => {
      if (hand.deal === "scan") scan(frame, hand);
      else if (hand.deal === "wipe") wipe(frame, hand);
      else if (hand.deal === "slide") slide(frame, hand);
      else if (hand.deal === "turn") turn(frame, hand);
      else if (hand.deal === "outline")
        framed(frame, hand, { color: "#000", stroke: { color: PINK, width: 0.14 } }, scaled(frame, 40));
      else
        framed(
          frame,
          hand,
          { color: pick([YELLOW, GREEN, PINK], frame.rand(`end${hand.key}`)) },
          scaled(frame, 44),
        );
    });
  },
};
