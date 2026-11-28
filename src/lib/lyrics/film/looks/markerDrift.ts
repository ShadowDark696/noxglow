import {
  beats,
  current,
  held,
  HOLD_STEP,
  marker,
  MARKER_WIDE,
  markerWord,
  scaled,
  pick,
  ramp,
  remember,
  scratched,
  since,
  swayed,
  VOWEL,
  type Beat,
  type Sway,
} from "../drift";
import { glow } from "../glow";
import { fitFont, upper, type FilmFrame, type FilmLook } from "../kit";

const SWAY: Sway = {
  across: 20,
  down: 17,
  turn: 2,
  periodAcross: 61,
  periodDown: 120,
  peakAcross: 41,
  peakDown: 40,
  peakTurn: 70,
  x: 7,
  y: -5,
};
const PLAIN = 70;
const LOUD = 92;
const ROOM = 0.89;
const COLOURS = ["#1fa6ff", "#915fff", "#fff452", "#ff58fd"];
const LONG_NOTE = 0.8;
const FULL = 98;
const LEADING = 0.92;
const timeline = remember((lines) => beats(lines, 5));

const loud = (beat: Beat) => beat.last || (beat.place === 0 && beat.group.length >= 5);
const wholeLine = (beat: Beat) => beat.line % 10 === 9 && beat.group.length >= 2;
const room = (frame: FilmFrame) => (frame.width * ROOM) / (0.92 * MARKER_WIDE);

function stack(frame: FilmFrame, beat: Beat): void {
  const context = frame.context;
  const colour = pick(COLOURS, frame.rand(`full${beat.line}:${beat.group[0]!.start}`));
  const count = beat.group.length;
  const size = Math.min(scaled(frame, FULL), (frame.height * 0.72) / (count * LEADING));
  swayed(frame, SWAY, () =>
    scratched(context, frame, (pen) => {
      beat.group.forEach((word, at) => {
        if (frame.time < word.start) return;
        const text = upper(word.text);
        markerWord(pen, frame, {
          key: `${beat.line}:${at}`,
          text,
          size: fitFont(context, text, marker, size, room(frame)),
          x: 0,
          y: (at - (count - 1) / 2) * size * LEADING,
          colour,
          alpha: ramp(frame.time - word.start, 0.04, 0.5, 1),
          blur: scaled(frame, ramp(frame.time - word.start, 0.066, 26, 0)),
        });
      });
    }),
  );
}

export const markerDrift: FilmLook = {
  id: "marker-drift",
  name: "Marker Drift",
  fonts: [marker(100)],
  effects: [glow(0.5, 0.5)],
  draw: (frame) => {
    const beat = current(timeline(frame), frame.time);
    if (!beat) return;
    if (wholeLine(beat)) return stack(frame, beat);
    const context = frame.context;
    const elapsed = frame.time - beat.start;
    const isLoud = loud(beat);
    const colour = isLoud ? pick(COLOURS, frame.rand(`colour${beat.key}`)) : "#fff";
    const text = upper(beat.text);
    const long = isLoud && beat.end - beat.start >= LONG_NOTE;
    const shown = long ? held(text, elapsed) : text;
    const vowel = text.search(VOWEL);
    const steps = Math.min(elapsed / HOLD_STEP, 6);
    const growing =
      long && vowel >= 0 && steps < 6
        ? { index: vowel + Math.floor(steps), share: steps - Math.floor(steps) }
        : undefined;
    const size = fitFont(
      context,
      long ? held(text, 1) : shown,
      marker,
      scaled(frame, isLoud ? LOUD : PLAIN),
      room(frame),
    );
    const arrive = ramp(elapsed, 0.05, 20, 0);
    const leaving = beat.gap > 0.2 ? since(frame.time, beat.end - 0.34, 0.34) : 0;
    const stretch = long && elapsed < 0.62 ? 12 : 0;
    const closing = beat.gap <= 0.2 ? ramp(beat.end - frame.time, 0.05, 0.45, 1) : 1;
    const alpha = ramp(elapsed, 0.04, 0.5, 1) * closing * (1 - 0.7 * leaving);
    const x = -scaled(frame, 225) * leaving * leaving;
    swayed(frame, SWAY, () =>
      scratched(context, frame, (pen) =>
        markerWord(pen, frame, {
          key: beat.key,
          text: shown,
          size,
          x,
          y: 0,
          colour,
          alpha,
          blur: scaled(frame, Math.max(arrive, stretch, closing < 1 ? 14 : 0)),
          leaving,
          growing,
        }),
      ),
    );
  },
};
