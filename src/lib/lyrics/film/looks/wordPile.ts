import { sheen } from "../effects";
import type { FilmLook } from "../kit";
import { drawPile, pileBlocks, type PileStyle, type Shape } from "../pile";

const ORDER: Shape[] = ["pile", "alone", "split", "split", "pile", "pile", "pile", "stairs"];
const STYLE: PileStyle = {
  font: (px) => `italic 800 ${px}px Inter`,
  letters: "lower",
  alone: { em: 86, y: 265 },
  pile: { em: 78, ys: [181, 261, 341] },
  split: { small: 50, large: 150, wide: 413, largeY: 298, gap: 74.5 },
  stairs: { small: 52, large: 154, ys: [140, 230, 308], left: 120, right: 124 },
  wide: 478,
};

export const wordPile: FilmLook = {
  id: "word-pile",
  name: "Word Pile",
  fonts: [STYLE.font(100)],
  effects: [sheen(0.45, 0.5)],
  draw: (frame) => drawPile(frame, STYLE, pileBlocks(frame.lines, ORDER)),
};
