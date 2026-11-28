import type { FilmLook } from "./kit";
import { goldDrift } from "./looks/goldDrift";
import { lyricScroll } from "./looks/lyricScroll";
import { playbackScreen } from "./looks/playbackScreen";
import { rainbowStairs } from "./looks/rainbowStairs";
import { stackAttack } from "./looks/stackAttack";
import { lightHand } from "./looks/lightHand";
import { negativeStack } from "./looks/negativeStack";
import { wordFloat } from "./looks/wordFloat";
import { wordPile } from "./looks/wordPile";

export const filmLooks: FilmLook[] = [
  rainbowStairs,
  stackAttack,
  goldDrift,
  lyricScroll,
  playbackScreen,
  wordFloat,
  wordPile,
  negativeStack,
  lightHand,
];

export function findFilm(id: string | null | undefined): FilmLook | null {
  return filmLooks.find((look) => look.id === id) ?? null;
}
