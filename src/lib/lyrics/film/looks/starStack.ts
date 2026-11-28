import { softCrisp, specks } from "../crisp";
import { clamp01, fitFont, paint, type FilmFrame, type FilmLine, type FilmLook, type FilmWord } from "../kit";

interface Card {
  start: number;
  end: number;
  words: FilmWord[];
  side: boolean;
}

const serif = (px: number) => `${px}px "Playfair Display"`;
const round = (px: number) => `${px}px Fredoka`;
const roundTurkish = (px: number) => `${px}px Quicksand`;
const COLORS = ["rgb(244, 80, 247)", "rgb(252, 252, 255)", "rgb(26, 36, 232)"];
const SIZE = 0.0846;
const PITCH = 0.0977;
const SLANT = -0.21;
const MIDDLE = 0.5047;
const SALT = 29;
const SIDE_CHANCE = 0.25;
const PINK_STEPS = [0, 4, 8, 10, 14, 18, 22, 26, 28, 32, 36, 40];
const PINK_SIZES = [6, 10, 13, 17, 20.5, 24, 28, 32, 29, 26, 24, 22].map((value) => value / 512);
const LINE_STEPS = [0, 4, 8, 12, 14, 18, 22, 26, 30, 32, 36, 40, 44];
const LINE_SIZES = [29.5, 32.5, 34.7, 37.2, 39.9, 42, 44.8, 46.8, 49.4, 52.9, 55.4, 51.8, 48.7].map(
  (value) => value / 512,
);
const STAR_DELAY = 14 / 30;
const PINK_TURN = 0.46;
const LINE_TURN = -0.33;

let cache: { lines: FilmLine[]; cards: Card[] } | null = null;

function cardsOf(lines: FilmLine[], rand: (key: string) => number): Card[] {
  const cards: Card[] = [];
  for (const line of lines) {
    const first = cards.length;
    let at = 0;
    while (at < line.words.length) {
      const key = `${SALT}:${line.index}:${at}`;
      const take = Math.floor(rand(`size:${key}`) * 4) + 1;
      const words = line.words.slice(at, at + take);
      cards.push({
        start: words[0]!.start,
        end: line.end,
        words,
        side: words.length === 1 && rand(`side:${key}`) < SIDE_CHANCE,
      });
      at += take;
    }
    for (let place = first; place < cards.length - 1; place++) cards[place]!.end = cards[place + 1]!.start;
  }
  return cards;
}

function cardsFor(frame: FilmFrame): Card[] {
  if (cache?.lines !== frame.lines) cache = { lines: frame.lines, cards: cardsOf(frame.lines, frame.rand) };
  return cache.cards;
}

function between(steps: number[], sizes: number[], at: number): number {
  if (at <= steps[0]!) return sizes[0]!;
  for (let place = 1; place < steps.length; place++) {
    if (at < steps[place]!) {
      const from = steps[place - 1]!;
      return sizes[place - 1]! + ((sizes[place]! - sizes[place - 1]!) * (at - from)) / (steps[place]! - from);
    }
  }
  return sizes[sizes.length - 1]!;
}

function star(context: CanvasRenderingContext2D, x: number, y: number, size: number, turn: number): void {
  context.beginPath();
  for (let point = 0; point < 10; point++) {
    const reach = ((point % 2 ? 0.46 : 1) * size) / 2;
    const angle = turn + (point * Math.PI) / 5;
    context.lineTo(x + Math.sin(angle) * reach, y - Math.cos(angle) * reach);
  }
  context.closePath();
}

function stars(frame: FilmFrame, card: Card | undefined): void {
  const context = frame.context;
  const { width, height, unit, time } = frame;
  const step = card ? Math.floor((time - card.start - STAR_DELAY) * 15) * 2 : -1;
  const live = step >= 0;
  if (live || card) {
    const size = (live ? between(PINK_STEPS, PINK_SIZES, step) : 0.0078125) * unit;
    context.fillStyle = "rgb(240, 85, 240)";
    star(context, width * 0.0586, height * 0.21, size, PINK_TURN);
    context.fill();
  }
  const size = between(LINE_STEPS, LINE_SIZES, step) * unit;
  context.save();
  context.globalAlpha = live ? 0.9 : 0.45;
  context.strokeStyle = "rgb(135, 60, 158)";
  context.lineWidth = (0.0033 * unit * size) / (0.09 * unit);
  context.lineJoin = "miter";
  star(context, width * 0.908, height * 0.789, size, LINE_TURN);
  context.stroke();
  context.restore();
}

const fadeIn = (word: FilmWord, time: number) =>
  clamp01((time - word.start) / Math.min(Math.max((word.end - word.start) * 0.33, 0.17), 0.4));

function draw(frame: FilmFrame): void {
  const context = frame.context;
  const { width, height, unit, time } = frame;
  const card = cardsFor(frame).find((item) => time >= item.start && time < item.end);
  stars(frame, card);
  if (!card) return;
  const scale = unit * frame.size;
  if (card.side) {
    const word = card.words[0]!;
    const font = /[şŞİğĞ]/.test(word.text) ? roundTurkish : round;
    const px = fitFont(context, word.text, font, 0.138 * scale, width * 0.34);
    paint(context, word.text, width * 0.81, height * 0.368, {
      font: font(px),
      color: "rgb(248, 248, 252)",
      skewX: SLANT,
      alpha: fadeIn(word, time),
    });
    return;
  }
  let px = SIZE * scale;
  for (const word of card.words) px = fitFont(context, word.text, serif, px, width * 0.88);
  const count = card.words.length;
  context.font = serif(px);
  const widths = card.words.map((word) => context.measureText(word.text).width);
  const widest = Math.max(...widths);
  card.words.forEach((word, at) => {
    if (time < word.start) return;
    const y = height * MIDDLE + (at - (count - 1) / 2) * PITCH * scale;
    const shift = count === 4 ? ((at % 2 ? 1 : -1) * (widest - widths[at]!)) / 2 : 0;
    paint(context, word.text, width * 0.504 + shift, y, {
      font: serif(px),
      color: COLORS[at % COLORS.length]!,
      skewX: SLANT,
      alpha: fadeIn(word, time),
    });
  });
}

export const starStack: FilmLook = {
  id: "star-stack",
  name: "Star Stack",
  fonts: [serif(100), round(100), roundTurkish(100)],
  effects: [softCrisp(0.2, 0.2), specks(0.002, 0.2)],
  draw,
};
