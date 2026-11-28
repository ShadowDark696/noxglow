import {
  beats,
  current,
  held,
  marker,
  MARKER_WIDE,
  markerWord,
  pick,
  ramp,
  remember,
  scaled,
  scratched,
  swayed,
  type Beat,
  type Sway,
} from "../drift";
import { sheen } from "../effects";
import { glow } from "../glow";
import { fitFont, paint, upper, type FilmFrame, type FilmLook } from "../kit";

const bold = (px: number) => `italic 900 ${px}px Montserrat`;
const SIZE = 71;
const OVER_SIZE = 62;
const BACK_SIZE = 118;
const DROP = 0.13;
const NEONS = ["#ff323b", "#14ff7e", "#ff3dfe", "#36c6ff", "#ffde3e"];
const OUTLINES = ["#49eaff", "#ffde3e", "#14ff7e"];
const BEHIND = ["#ff323b", "#ff3dfe"];
const PAIRS = ["#ff323b", "#14ff7e", "#36c6ff"];
const ACCENTS = ["#ff414b", "#ff323b", "#ffde3e", "#14ff7e"];
const SINGLES: Layout[] = [
  "bright",
  "bright",
  "stretch",
  "stretch",
  "flicker",
  "hollow",
  "bright",
  "stretch",
];
const LONG_LINES: Layout[] = ["over", "pair", "over"];
const PAIR_TILT = -0.17;
const SWAY: Sway = {
  across: 14.5,
  down: 14,
  turn: 2.7,
  periodAcross: 37,
  periodDown: 72,
  peakAcross: 30,
  peakDown: 30,
  peakTurn: 48,
  x: 2.5,
  y: -0.5,
};

type Layout = "bright" | "stretch" | "flicker" | "hollow" | "over" | "pair" | "scan" | "key";

interface Shot extends Beat {
  layout: Layout;
  head?: Beat;
  before?: Beat;
}

const shots = remember((lines) => {
  const all = beats(lines, 1000);
  let single = 0;
  let long = 0;
  let short = 0;
  let line = -1;
  let layout: Layout = "over";
  return all.map((beat, at): Shot => {
    if (beat.line !== line) {
      line = beat.line;
      if (beat.group.length >= 9 || (beat.line % 3 === 1 && beat.group.length >= 4))
        layout = LONG_LINES[long++ % LONG_LINES.length]!;
      else if (beat.group.length === 3) layout = short++ % 2 ? "key" : "scan";
      else layout = "bright";
    }
    if (layout === "bright") return { ...beat, layout: SINGLES[single++ % SINGLES.length]! };
    return {
      ...beat,
      layout,
      head: all.find((one) => one.line === beat.line && one.place === 0),
      before: beat.place > 0 ? all[at - 1] : undefined,
    };
  });
});

function plain(frame: FilmFrame, text: string, px: number, room: number, color: string, extra = {}): void {
  const size = fitFont(frame.context, text, bold, scaled(frame, px), room);
  paint(frame.context, text, 0, size * DROP, { font: bold(size), color, ...extra });
}

function backdrop(frame: FilmFrame, key: string, text: string, colour: string): void {
  const context = frame.context;
  context.font = marker(scaled(frame, BACK_SIZE));
  const squeeze = (frame.width * 0.84) / (context.measureText(text).width * 0.92 * MARKER_WIDE);
  const size = scaled(frame, BACK_SIZE) * Math.min(squeeze, 1);
  scratched(context, frame, (pen) =>
    markerWord(pen, frame, { key, text, size, x: 0, y: 0, colour, alpha: 1, blur: 0, thick: 0.05 }),
  );
}

function bright(frame: FilmFrame, shot: Shot): void {
  const text = upper(shot.text);
  const long = shot.layout === "stretch" && shot.end - shot.start >= 0.8;
  const shown = long ? held(text, frame.time - shot.start) : text;
  const size = fitFont(
    frame.context,
    long ? held(text, 1) : shown,
    bold,
    scaled(frame, SIZE),
    frame.width * 0.86,
  );
  paint(frame.context, shown, 0, size * DROP, {
    font: bold(size),
    color: pick(NEONS, frame.rand(`colour${shot.key}`)),
    alpha: ramp(frame.time - shot.start, 0.033, 0.6, 1),
  });
}

function hollow(frame: FilmFrame, shot: Shot): void {
  const text = upper(shot.text);
  const size = fitFont(frame.context, text, bold, scaled(frame, SIZE), frame.width * 0.86);
  const alpha = Math.min(
    ramp(frame.time - shot.start, 0.066, 0.3, 1),
    ramp(shot.end - frame.time, 0.066, 0.45, 1),
  );
  paint(frame.context, text, 0, size * DROP, {
    font: bold(size),
    color: "rgba(0, 0, 0, 0)",
    alpha,
    stroke: { color: pick(OUTLINES, frame.rand(`hollow${shot.key}`)), width: size * 0.028 },
  });
}

function flicker(frame: FilmFrame, shot: Shot): void {
  const text = upper(shot.text);
  if (frame.time - shot.start >= 0.03)
    backdrop(frame, shot.key, text, pick(BEHIND, frame.rand(`behind${shot.key}`)));
  plain(frame, text, OVER_SIZE, frame.width * 0.8, "#fff");
}

function over(frame: FilmFrame, shot: Shot): void {
  const head = shot.head ?? shot;
  backdrop(frame, head.key, upper(head.text), pick(BEHIND, frame.rand(`behind${head.key}`)));
  if (shot.place === 0) return;
  plain(frame, upper(shot.text), OVER_SIZE, frame.width * 0.8, "#fff");
}

function tilted(frame: FilmFrame, beat: Beat, x: number, y: number, alpha: number): void {
  const context = frame.context;
  const text = upper(beat.text);
  context.save();
  context.translate(x, y);
  context.rotate(PAIR_TILT);
  if (beat.place % 2 === 0) {
    const size = fitFont(context, text, bold, scaled(frame, 54), frame.width * 0.74);
    paint(context, text, 0, size * DROP, { font: bold(size), color: "#fff", alpha });
  } else {
    context.font = marker(scaled(frame, 92));
    const squeeze = (frame.width * 0.8) / (context.measureText(text).width * 0.92 * MARKER_WIDE);
    const colour = pick(PAIRS, frame.rand(`pair${beat.key}`));
    scratched(context, frame, (pen) =>
      markerWord(pen, frame, {
        key: beat.key,
        text,
        size: scaled(frame, 92) * Math.min(squeeze, 1),
        x: 0,
        y: 0,
        colour,
        alpha,
        blur: 0,
        thick: 0.03,
      }),
    );
  }
  context.restore();
}

function pair(frame: FilmFrame, shot: Shot): void {
  const elapsed = frame.time - shot.start;
  const side = shot.place % 2 === 0 ? 1 : -1;
  if (shot.before && elapsed < 0.4) {
    tilted(
      frame,
      shot.before,
      side * scaled(frame, 125),
      -side * scaled(frame, 68),
      0.8 * (1 - elapsed / 0.4),
    );
  }
  tilted(frame, shot, 0, 0, Math.min(elapsed / 0.05 + 0.4, 1));
}

function scan(frame: FilmFrame, shot: Shot): void {
  const pitch = scaled(frame, 62);
  const top = -pitch * (shot.group.length - 1) * 0.5;
  const accent = pick(ACCENTS, frame.rand(`scan${shot.line}`));
  shot.group.slice(0, shot.place + 1).forEach((word, at) => {
    const text = upper(word.text);
    const size = fitFont(frame.context, text, bold, scaled(frame, SIZE), frame.width * 0.86);
    paint(frame.context, text, 0, top + at * pitch + size * DROP, {
      font: bold(size),
      color: at === shot.place ? accent : "#fff",
    });
  });
}

function key(frame: FilmFrame, shot: Shot): void {
  const text = upper(shot.text);
  const size = fitFont(frame.context, text, bold, scaled(frame, shot.last ? 72 : 45), frame.width * 0.86);
  paint(frame.context, text, 0, size * DROP, {
    font: bold(size),
    color: shot.last ? pick(ACCENTS, frame.rand(`key${shot.line}`)) : "#fff",
    spacing: shot.last ? -size * 0.05 : 0,
  });
}

const DRAW: Record<Layout, (frame: FilmFrame, shot: Shot) => void> = {
  bright,
  stretch: bright,
  hollow,
  flicker,
  over,
  pair,
  scan,
  key,
};

export const colorBurst: FilmLook = {
  id: "color-burst",
  name: "Color Burst",
  fonts: [bold(100), marker(100)],
  effects: [glow(0.7, 0.2), sheen(0.25, 0.1, 0)],
  draw: (frame) => {
    const shot = current(shots(frame), frame.time);
    if (shot) swayed(frame, SWAY, () => DRAW[shot.layout](frame, shot));
  },
};
