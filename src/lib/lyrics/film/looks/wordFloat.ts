import { glow } from "../glow";
import { groupAt, groupWords, paint, tween, upper, type FilmLook } from "../kit";

const face = (px: number) => `italic 900 ${px}px Montserrat`;
const GOLD = "#ffe71e";
const BASE = 57;
const BIG = BASE * 1.8;
const STEP = 0.033;
const SWAY = { across: 14.5, down: 14, turn: 2.7, slowAcross: 35.5, slowDown: 68, x: 2.5, y: -0.5 };
const ECHOES = [47, 27];

function settle(value: number): number {
  return 1 - (1 - value) ** 2;
}

export const wordFloat: FilmLook = {
  id: "word-float",
  name: "Word Float",
  fonts: [face(100)],
  effects: [glow(0.5, 0.5)],
  draw: (frame) => {
    const group = groupAt(groupWords(frame.lines, 10), frame.time);
    if (!group) return;
    const index = group.words.filter((word) => frame.time >= word.start).length - 1;
    if (index < 0) return;
    const word = group.words[index]!;
    const last = index === group.words.length - 1;
    const scale = (frame.unit * frame.size) / 512;
    const beat = frame.time * 30;
    const wave = (period: number) => Math.cos((2 * Math.PI * beat) / period);
    const x = frame.width / 2 + (SWAY.x + SWAY.across * wave(SWAY.slowAcross)) * scale;
    const y = frame.height / 2 + (SWAY.y + SWAY.down * wave(SWAY.slowDown)) * scale;
    const tilt = (SWAY.turn * wave(SWAY.slowAcross * 1.3) * Math.PI) / 180;
    const text = upper(word.text);
    const elapsed = frame.time - word.start;
    let px = (last ? BIG : BASE) * scale;
    frame.context.font = face(px);
    const width = frame.context.measureText(text).width;
    if (width > frame.width * 0.86) px *= (frame.width * 0.86) / width;
    const pop = tween(elapsed - STEP, 2 * STEP, 0.6, 1, settle);
    const ink = { font: face(px), rotate: tilt, scaleX: pop, scaleY: pop };
    const lift = px * 0.13;
    if (last && group.key.endsWith(":0") && Number(group.key.split(":")[0]) % 4 === 1) {
      const fade = Math.min(1, elapsed / STEP);
      ECHOES.forEach((gap, at) => {
        const shift = gap * scale * (1 - fade) * (at + 1);
        paint(frame.context, text, x - shift, y + lift, { ...ink, color: GOLD, alpha: 0.5 });
      });
    }
    paint(frame.context, text, x, y + lift, { ...ink, color: last ? GOLD : "#fff" });
  },
};
