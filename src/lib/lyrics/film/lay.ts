import type { FilmWord } from "./kit";

export interface Placed {
  word: FilmWord;
  text: string;
  x: number;
  width: number;
}

export function layWords(
  context: CanvasRenderingContext2D,
  words: FilmWord[],
  font: string,
  spacing = 0,
  shape = (text: string) => text,
): { items: Placed[]; width: number } {
  context.save();
  context.font = font;
  context.letterSpacing = `${spacing}px`;
  const space = context.measureText(" ").width;
  let x = 0;
  const items = words.map((word, at) => {
    const text = shape(word.text);
    const width = context.measureText(text).width;
    const item = { word, text, x, width };
    x += width + (at < words.length - 1 ? space : 0);
    return item;
  });
  context.restore();
  return { items, width: x };
}

export function layLetters(
  context: CanvasRenderingContext2D,
  text: string,
  font: string,
  spacing = 0,
): { letter: string; x: number }[] {
  context.save();
  context.font = font;
  context.letterSpacing = `${spacing}px`;
  const letters = Array.from(text);
  const out = letters.map((letter, at) => ({
    letter,
    x: context.measureText(letters.slice(0, at).join("")).width,
  }));
  context.restore();
  return out;
}

export function sungShare(word: FilmWord, time: number, least = 0.05): number {
  return Math.min(Math.max((time - word.start) / Math.max(word.end - word.start, least), 0), 1);
}

export function splitBy<T>(list: T[], counts: number[]): T[][] {
  let from = 0;
  return counts.map((count) => {
    const part = list.slice(from, from + count);
    from += count;
    return part;
  });
}
