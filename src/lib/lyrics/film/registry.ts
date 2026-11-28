import type { FilmLook } from "./kit";
import { goldDrift } from "./looks/goldDrift";
import { lyricScroll } from "./looks/lyricScroll";
import { playbackScreen } from "./looks/playbackScreen";
import { rainbowStairs } from "./looks/rainbowStairs";
import { stackAttack } from "./looks/stackAttack";

export const filmLooks: FilmLook[] = [rainbowStairs, stackAttack, goldDrift, lyricScroll, playbackScreen];

export function findFilm(id: string | null | undefined): FilmLook | null {
  return filmLooks.find((look) => look.id === id) ?? null;
}
