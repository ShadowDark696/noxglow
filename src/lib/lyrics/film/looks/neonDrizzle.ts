import { glow } from "../glow";
import { clamp01, fitFont, groupAt, groupWords, paint, upper, type FilmLook } from "../kit";
import { layLetters, layWords } from "../lay";
import { rain } from "../water";

const poster = (px: number) => `400 ${px}px Staatliches`;
const SIZE = 0.102;
const SPREAD = 0.02;
const BEAT = 1 / 12;
const RISE = 0.125;
const HOLD_SHARE = 0.19;
const FADE_SHARE = 0.38;
const LETTER_LAG = 0.14;
const MOST_HOLD = 0.5;
const MOST_FADE = 1;
const REACH = 0.012;
const DUST = 0.3;
const INK = "#f1ffff";

const smooth = (value: number) => value * value * (3 - 2 * value);

export const neonDrizzle: FilmLook = {
  id: "neon-drizzle",
  name: "Neon Drizzle",
  fonts: [poster(100)],
  effects: [
    rain({
      size: 1,
      texture: DUST,
      blur: 0,
      speed: 0,
      noise: 0,
      intensity: 0.52,
      range: 0.54,
      reach: REACH,
      over: [glow(0.44, 0.28, [1, 1, 1], 1)],
    }),
    rain({ size: 0, texture: DUST, blur: 0, speed: 0, noise: 0, intensity: 0.57, range: 0, reach: REACH }),
  ],
  draw: (frame) => {
    const context = frame.context;
    const beat = Math.floor(frame.time / BEAT + 0.001) * BEAT;
    const group = groupAt(groupWords(frame.lines, 8), frame.time);
    if (!group) return;
    const text = upper(group.words.map((word) => word.text).join(" "));
    const px = fitFont(context, text, poster, SIZE * frame.unit * frame.size, 0.82 * frame.width);
    const font = poster(px);
    const spacing = SPREAD * px;
    const laid = layWords(context, group.words, font, spacing, upper);
    const left = (frame.width - laid.width) / 2;
    const y = frame.height * 0.506;
    const length = group.end - group.start;
    const hold = Math.min(HOLD_SHARE * length, MOST_HOLD);
    const fade = Math.min(FADE_SHARE * length, MOST_FADE);
    for (const item of laid.items) {
      const rise = clamp01((beat - item.word.start + 0.04) / RISE);
      if (rise <= 0) continue;
      const leave = item.word.end + hold - BEAT / 2;
      for (const { letter, x } of layLetters(context, item.text, font, spacing)) {
        const lag = (x / Math.max(item.width, 1)) * LETTER_LAG * fade;
        const alpha = rise * (1 - smooth(clamp01((beat - leave - lag) / fade)));
        if (alpha <= 0) continue;
        paint(context, letter, left + item.x + x, y, { font, align: "left", alpha, spacing, color: INK });
      }
    }
  },
};
