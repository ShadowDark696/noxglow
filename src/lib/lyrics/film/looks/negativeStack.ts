import { fringe } from "../effects";
import type { FilmLook } from "../kit";
import { drawPile, pileBlocks, type PileStyle, type Shape } from "../pile";

const ORDER: Shape[] = ["pile", "pile", "split", "pile", "alone", "alone", "alone", "alone"];
const STYLE: PileStyle = {
  font: (px) => `italic 900 ${px}px Roboto`,
  letters: "upper",
  alone: { em: 80.5, y: 265 },
  pile: { em: 80.5, ys: [190.5, 265, 340.5] },
  split: { small: 54, large: 165, wide: 372, largeY: 297, gap: 60 },
  stairs: { small: 54, large: 160, ys: [140, 222, 308], left: 120, right: 124 },
  wide: 470,
};

export const negativeStack: FilmLook = {
  id: "negative-stack",
  name: "Negative Stack",
  fonts: [STYLE.font(100)],
  blend: "difference",
  effects: [fringe(0.9)],
  draw: (frame) => drawPile(frame, STYLE, pileBlocks(frame.lines, ORDER)),
};
