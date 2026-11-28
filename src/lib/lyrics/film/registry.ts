import type { FilmLook } from "./kit";
import { rainbowStairs } from "./looks/rainbowStairs";

export const filmLooks: FilmLook[] = [rainbowStairs];

export function findFilm(id: string | null | undefined): FilmLook | null {
  return filmLooks.find((look) => look.id === id) ?? null;
}
