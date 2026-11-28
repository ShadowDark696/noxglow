import { glow } from "../glow";
import { clamp01, fitFont, groupAt, groupWords, lerp, paint, type FilmLook } from "../kit";
import { layWords, splitBy, sungShare } from "../lay";
import { ripple } from "../sweep";
import { rain } from "../water";

const round = (px: number) => `800 ${px}px Lexend`;
const SIZE = 0.053;
const PITCH = 0.08;
const NEAR: [number, number] = [0.7, 1.1];
const SLOW_IN = 1.5;

export const wetGlass: FilmLook = {
  id: "wet-glass",
  name: "Wet Glass",
  fonts: [round(100)],
  effects: [
    ripple({ speed: 0.18, size: 0.25, intensity: -0.33, distortion: 0.38 }),
    rain({
      texture: 0,
      speed: 0.09,
      size: 0,
      range: 0.5,
      noise: 0,
      intensity: 0.2,
      blur: 0,
      reach: 0.012,
      over: [glow(0.5, 0.5)],
    }),
  ],
  draw: (frame) => {
    const context = frame.context;
    const group = groupAt(groupWords(frame.lines, 10), frame.time);
    if (!group) return;
    const count = group.words.length;
    const head = count > 2 ? Math.round(count * 0.4) : count;
    const rows = splitBy(group.words, head < count ? [head, count - head] : [head]);
    const zoom = lerp(
      NEAR[0],
      NEAR[1],
      clamp01((frame.time - group.start) / Math.max(group.end - group.start, 0.1)),
    );
    const longest = rows
      .map((row) => row.map((word) => word.text).join(" "))
      .sort((a, b) => b.length - a.length)[0]!;
    const base = SIZE * frame.unit * frame.size;
    const px = fitFont(context, longest, round, base, (0.92 * frame.width) / NEAR[1]);
    const font = round(px);
    const red = rows.length > 1 && Number(group.key.split(":")[0]) % 2 === 0;
    context.save();
    context.translate(frame.width / 2, frame.height * 0.465);
    context.scale(zoom, zoom);
    rows.forEach((row, at) => {
      const laid = layWords(context, row, font);
      const y = at * PITCH * frame.unit * (px / base) * frame.size;
      for (const item of laid.items) {
        const shown = Math.max(
          sungShare(item.word, frame.time),
          Math.min((frame.time - item.word.start) / SLOW_IN, 1),
        );
        if (shown <= 0) continue;
        paint(context, item.text, item.x - laid.width / 2, y, {
          font,
          align: "left",
          alpha: shown,
          color: red && at === 0 ? "#ff0000" : "#ffffff",
        });
      }
    });
    context.restore();
  },
};
