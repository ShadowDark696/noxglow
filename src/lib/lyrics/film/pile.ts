import { clamp01, lower, paint, upper, type FilmFrame, type FilmLine, type FilmWord } from "./kit";
import { onBoard } from "./list";

export type Shape = "alone" | "pile" | "split" | "stairs";

export interface PileStyle {
  font: (px: number) => string;
  letters: "lower" | "upper";
  alone: { em: number; y: number };
  pile: { em: number; ys: [number, number, number] };
  split: { small: number; large: number; wide: number; largeY: number; gap: number };
  stairs: { small: number; large: number; ys: [number, number, number]; left: number; right: number };
  wide: number;
}

interface Block {
  shape: Shape;
  rows: FilmWord[][];
  start: number;
  end: number;
}

const MIDDLE = 256;
const known = new WeakMap<FilmLine[], Map<string, Block[]>>();

function blocksOf(line: FilmLine, order: Shape[], pileRows: number): Block[] {
  const out: Block[] = [];
  const take = (from: number, count: number) => line.words.slice(from, from + count);
  let at = 0;
  let turn = line.index;
  while (at < line.words.length) {
    const left = line.words.length - at;
    const shape = order[turn % order.length]!;
    const start = line.words[at]!.start;
    let block: Pick<Block, "shape" | "rows">;
    if (left === 1 || shape === "alone") {
      const count = shape === "alone" && left > 2 ? 1 : Math.min(left, 2);
      block = { shape: "alone", rows: [take(at, count)] };
      at += count;
    } else if (left === 2) {
      block = { shape: "alone", rows: [take(at, 2)] };
      at += 2;
    } else if (shape === "pile") {
      const middle = left === pileRows + 1 && line.words[at + 1]!.text.length === 1 ? 2 : 1;
      block = { shape: "pile", rows: [take(at, 1), take(at + 1, middle), take(at + 1 + middle, 3 - middle)] };
      at += 4;
    } else if (shape === "split") {
      block = { shape: "split", rows: [take(at, 2), take(at + 2, 1)] };
      at += 3;
    } else {
      block = { shape: "stairs", rows: [take(at, 1), take(at + 1, 1), take(at + 2, 1)] };
      at += 3;
    }
    out.push({ ...block, start, end: line.end });
    turn++;
  }
  out.forEach((block, index) => {
    const next = out[index + 1];
    if (next) block.end = next.start;
  });
  return out;
}

export function pileBlocks(lines: FilmLine[], order: Shape[], pileRows = 3): Block[] {
  let byOrder = known.get(lines);
  if (!byOrder) known.set(lines, (byOrder = new Map()));
  const key = order.join();
  const cached = byOrder.get(key);
  if (cached) return cached;
  const all = lines.flatMap((line) => blocksOf(line, order, pileRows));
  all.forEach((block, index) => {
    const next = all[index + 1];
    if (next) block.end = Math.min(block.end, next.start);
  });
  byOrder.set(key, all);
  return all;
}

function shown(words: FilmWord[], style: PileStyle, shout = false): string[] {
  return words.map((word) => (shout || style.letters === "upper" ? upper(word.text) : lower(word.text)));
}

function fadeOf(word: FilmWord, time: number): number {
  return clamp01((time - word.start) / Math.max(Math.min((word.end - word.start) / 4, 0.12), 1 / 30));
}

interface Row {
  words: FilmWord[];
  x: number;
  y: number;
  em: number;
  room: number;
  align?: "left" | "center" | "right";
  shout?: boolean;
}

function row(context: CanvasRenderingContext2D, time: number, style: PileStyle, spec: Row): void {
  const texts = shown(spec.words, style, spec.shout);
  context.font = style.font(100);
  context.letterSpacing = "0px";
  const space = context.measureText(" ").width / 100;
  const sizes = texts.map((text) => context.measureText(text).width / 100);
  const span = sizes.reduce((sum, size) => sum + size, 0) + space * (texts.length - 1);
  const px = Math.min(spec.em, spec.room / span);
  const align = spec.align ?? "center";
  let left = align === "center" ? spec.x - (span * px) / 2 : align === "right" ? spec.x - span * px : spec.x;
  texts.forEach((text, index) => {
    const alpha = fadeOf(spec.words[index]!, time);
    if (alpha > 0) paint(context, text, left, spec.y, { font: style.font(px), align: "left", alpha });
    left += (sizes[index]! + space) * px;
  });
}

export function drawPile(frame: FilmFrame, style: PileStyle, blocks: Block[]): void {
  const block = blocks.find((one) => frame.time >= one.start && frame.time < one.end);
  if (!block) return;
  onBoard(frame, (context) => {
    const put = (spec: Row) => row(context, frame.time, style, spec);
    const ys = style.pile.ys;
    const rows = block.rows;
    if (block.shape === "alone") {
      const only = rows[0]!;
      context.font = style.font(100);
      context.letterSpacing = "0px";
      const span = context.measureText(shown(only, style).join(" ")).width / 100;
      if (only.length === 2 && span * style.alone.em > style.wide * 1.3) {
        const em = style.pile.em;
        put({ words: only.slice(0, 1), x: MIDDLE, y: ys[0] + (ys[1] - ys[0]) / 2, em, room: style.wide });
        put({ words: only.slice(1), x: MIDDLE, y: ys[1] + (ys[2] - ys[1]) / 2, em, room: style.wide });
      } else put({ words: only, x: MIDDLE, y: style.alone.y, em: style.alone.em, room: style.wide });
    } else if (block.shape === "pile") {
      rows.forEach((words, index) =>
        put({ words, x: MIDDLE, y: ys[index]!, em: style.pile.em, room: style.wide }),
      );
    } else if (block.shape === "split") {
      const split = style.split;
      context.font = style.font(100);
      const big = Math.min(
        split.large,
        (split.wide / context.measureText(upper(rows[1]![0]!.text)).width) * 100,
      );
      put({
        words: rows[0]!,
        x: MIDDLE,
        y: split.largeY - (big * 0.36 + split.gap),
        em: split.small,
        room: style.wide,
      });
      put({ words: rows[1]!, x: MIDDLE, y: split.largeY, em: split.large, room: split.wide, shout: true });
    } else {
      const stairs = style.stairs;
      put({
        words: rows[0]!,
        x: MIDDLE - stairs.left,
        y: stairs.ys[0],
        em: stairs.small,
        room: style.wide,
        align: "left",
      });
      put({ words: rows[1]!, x: MIDDLE, y: stairs.ys[1], em: stairs.large, room: style.wide, shout: true });
      put({
        words: rows[2]!,
        x: MIDDLE + stairs.right,
        y: stairs.ys[2],
        em: stairs.small,
        room: style.wide,
        align: "right",
      });
    }
  });
}
