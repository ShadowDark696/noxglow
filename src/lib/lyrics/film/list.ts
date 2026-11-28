import { lower, upper, type FilmFrame, type FilmLine, type FilmWord } from "./kit";

export const BOARD = 512;
const MEASURE_PX = 100;

export interface ListStyle {
  font: (px: number) => string;
  size: number;
  pitch: number;
  x: number;
  y: number;
  before: number;
  after: number;
  fill: number;
  limit: number;
  read: number;
  rowCase: "typed" | "first";
  wrap: boolean;
}

export interface ListWord extends FilmWord {
  shown: string;
  at: number;
  wide: number;
}

export interface ListRow {
  key: string;
  text: string;
  words: ListWord[];
  start: number;
  end: number;
  wide: number;
}

export interface RowVisit {
  row: ListRow;
  place: number;
  ride: number;
  left: number;
  type: number;
  y: number;
}

export function onBoard(
  frame: FilmFrame,
  paint: (context: CanvasRenderingContext2D, width: number) => void,
): void {
  const context = frame.context;
  const scale = (frame.unit * frame.size) / BOARD;
  context.save();
  context.translate(frame.width / 2, frame.height / 2);
  context.scale(scale, scale);
  context.translate(-BOARD / 2, -BOARD / 2);
  paint(context, frame.width / scale);
  context.restore();
}

function sentenceCase(text: string): string {
  const low = lower(text);
  return upper(low.slice(0, 1)) + low.slice(1);
}

const cache = new WeakMap<FilmLine[], Map<string, ListRow[]>>();

export function rowsFor(frame: FilmFrame, style: ListStyle): ListRow[] {
  const lines = frame.lines;
  let byStyle = cache.get(lines);
  if (!byStyle) cache.set(lines, (byStyle = new Map()));
  const ready = document.fonts.check(style.font(MEASURE_PX));
  const key = `${style.font(1)}:${style.fill}:${style.size}:${style.rowCase}:${ready}`;
  const known = byStyle.get(key);
  if (known) return known;
  const context = frame.context;
  context.save();
  context.letterSpacing = "0px";
  context.font = style.font(MEASURE_PX);
  const space = context.measureText(" ").width / MEASURE_PX;
  const measure = (text: string) => context.measureText(text).width / MEASURE_PX;
  const room = style.fill / style.size;
  const rows: ListRow[] = [];
  for (const line of lines) {
    let pending: FilmWord[] = [];
    let used = 0;
    const flush = () => {
      if (!pending.length) return;
      const joined = pending.map((word) => word.text).join(" ");
      const text = style.rowCase === "first" ? sentenceCase(joined) : joined;
      const parts = text.split(" ");
      let at = 0;
      const words = pending.map((word, index) => {
        const shown = parts[index] ?? word.text;
        const placed = { ...word, shown, at, wide: measure(shown) };
        at += placed.wide + space;
        return placed;
      });
      rows.push({
        key: `${line.index}:${rows.length}`,
        text,
        words,
        start: pending[0]!.start,
        end: line.end,
        wide: at - space,
      });
      pending = [];
      used = 0;
    };
    for (const word of line.words) {
      const wide = measure(style.rowCase === "first" ? lower(word.text) : word.text);
      if (pending.length && used + space + wide > room) flush();
      used += (pending.length ? space : 0) + wide;
      pending.push(word);
    }
    flush();
  }
  rows.forEach((row, at) => {
    const next = rows[at + 1];
    if (!next) return;
    row.end = next.start;
    const last = row.words[row.words.length - 1]!;
    last.end = Math.min(last.end, row.end);
  });
  context.restore();
  byStyle.set(key, rows);
  return rows;
}

function currentRow(rows: ListRow[], time: number): number {
  if (!rows.length || time < rows[0]!.start || time >= rows[rows.length - 1]!.end) return -1;
  let found = 0;
  for (let at = 0; at < rows.length; at++) if (rows[at]!.start <= time) found = at;
  return found;
}

function rise(elapsed: number): number {
  return 1 - (1 - Math.min(Math.max(elapsed / 0.4, 0), 1)) ** 2.2;
}

export function scrollRows(
  context: CanvasRenderingContext2D,
  time: number,
  style: ListStyle,
  rows: ListRow[],
  visit: (state: RowVisit) => void,
): void {
  const now = currentRow(rows, time);
  if (now < 0) return;
  const ride = now === 0 ? 1 : rise(time - rows[now]!.start);
  const wraps = style.wrap && rows.length >= style.before + style.after + 1;
  for (let at = now - style.before; at <= now + style.after; at++) {
    const row = rows[wraps ? ((at % rows.length) + rows.length) % rows.length : at];
    if (!row) continue;
    const place = now - at;
    const shrink = Math.min(1, style.limit / (row.wide * style.size * style.read));
    context.save();
    const y = style.y + style.pitch * (-place + 1 - ride);
    context.translate(style.x, y);
    visit({ row, place, ride, left: rows[now]!.end - time, type: style.size * shrink, y });
    context.restore();
  }
}
