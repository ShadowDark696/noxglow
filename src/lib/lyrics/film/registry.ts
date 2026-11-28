import type { FilmLook } from "./kit";
import { goldDrift } from "./looks/goldDrift";
import { lyricScroll } from "./looks/lyricScroll";
import { playbackScreen } from "./looks/playbackScreen";
import { rainbowStairs } from "./looks/rainbowStairs";
import { stackAttack } from "./looks/stackAttack";
import { colorBurst } from "./looks/colorBurst";
import { flickerSerif } from "./looks/flickerSerif";
import { lightHand } from "./looks/lightHand";
import { markerDrift } from "./looks/markerDrift";
import { mixDeck } from "./looks/mixDeck";
import { movingLyrics } from "./looks/movingLyrics";
import { musicPlayer } from "./looks/musicPlayer";
import { crt } from "./looks/crt";
import { scanline } from "./looks/scanline";
import { fisheyeTube } from "./looks/fisheyeTube";
import { horrorStretch } from "./looks/horrorStretch";
import { tealSweep } from "./looks/tealSweep";
import { rubberSway } from "./looks/rubberSway";
import { wetGlass } from "./looks/wetGlass";
import { neonDrizzle } from "./looks/neonDrizzle";
import { redStage } from "./looks/redStage";
import { boltPop } from "./looks/boltPop";
import { redSparkle } from "./looks/redSparkle";
import { prismRows } from "./looks/prismRows";
import { tornPaper } from "./looks/tornPaper";
import { starStack } from "./looks/starStack";
import { clippedLabels } from "./looks/clippedLabels";
import { wallScrawl } from "./looks/wallScrawl";
import { lensBurst } from "./looks/lensBurst";
import { stackedPoster } from "./looks/stackedPoster";
import { negativeStack } from "./looks/negativeStack";
import { neonScatter } from "./looks/neonScatter";
import { swipeNeon } from "./looks/swipeNeon";
import { vhs } from "./looks/vhs";
import { wideStack } from "./looks/wideStack";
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
  vhs,
  markerDrift,
  flickerSerif,
  wideStack,
  mixDeck,
  swipeNeon,
  colorBurst,
  neonScatter,
  movingLyrics,
  musicPlayer,
  crt,
  scanline,
  fisheyeTube,
  horrorStretch,
  tealSweep,
  rubberSway,
  wetGlass,
  neonDrizzle,
  redStage,
  boltPop,
  redSparkle,
  prismRows,
  tornPaper,
  starStack,
  clippedLabels,
  wallScrawl,
  lensBurst,
  stackedPoster,
];

export function findFilm(id: string | null | undefined): FilmLook | null {
  return filmLooks.find((look) => look.id === id) ?? null;
}
