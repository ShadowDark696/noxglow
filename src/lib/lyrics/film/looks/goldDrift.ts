import { paint, type FilmLine, type FilmLook, type FilmWord } from "../kit";

const face = (px: number) => `italic 400 ${px}px "Bodoni Moda"`;
const GOLD = "#ffd13d";
const SIZE_BY_COUNT = [0.08, 0.08, 0.088, 0.096];
const BIG = 1.5;
const ROW = 0.0727;
const GROWTH = 0.381;
const MOST_GROWTH = 1.571;
const PAIR_TUCK = 0.06;

interface Cluster {
  words: FilmWord[];
  start: number;
  end: number;
  big: boolean;
}

interface Placed {
  word: FilmWord;
  x: number;
  y: number;
  px: number;
  align: CanvasTextAlign;
}

function clusters(lines: FilmLine[], rand: (key: string) => number): Cluster[] {
  const out: Cluster[] = [];
  for (const line of lines) {
    let at = 0;
    let count = 0;
    while (at < line.words.length) {
      const left = line.words.length - at;
      const take =
        line.words.length <= 4
          ? left
          : Math.min(1 + Math.floor(rand(`len:${line.index}:${count}`) * 4), left);
      const words = line.words.slice(at, at + take);
      at += take;
      const next = line.words[at];
      out.push({
        words,
        start: words[0]!.start,
        end: next ? next.start : line.end,
        big: rand(`big:${line.index}:${count}`) > 0.5,
      });
      count++;
    }
  }
  return out;
}

function arrange(context: CanvasRenderingContext2D, cluster: Cluster, unit: number): Placed[] {
  const words = cluster.words;
  const px = SIZE_BY_COUNT[words.length - 1]! * unit;
  const width = (text: string, size: number) => {
    context.font = face(size);
    return context.measureText(text).width;
  };
  if (words.length === 1)
    return [{ word: words[0]!, x: 0, y: 0, px: cluster.big ? px * BIG : px, align: "center" }];
  if (words.length === 2) {
    const space = width(" ", px);
    const first = width(words[0]!.text, px);
    const second = width(words[1]!.text, px);
    const left = -(first + space + second) / 2;
    return [
      { word: words[0]!, x: left, y: 0, px, align: "left" },
      { word: words[1]!, x: left + first + space, y: 0, px, align: "left" },
    ];
  }
  if (words.length === 3) {
    const middle = px * 2;
    const half = width(words[1]!.text, middle) / 2;
    return [
      { word: words[0]!, x: half, y: -0.144 * unit, px, align: "right" },
      { word: words[1]!, x: 0, y: -0.025 * unit, px: middle, align: "center" },
      { word: words[2]!, x: -half, y: 0.131 * unit, px, align: "left" },
    ];
  }
  const reach = (Math.max(...words.map((word) => width(word.text, px))) / 2) * (1 - PAIR_TUCK);
  return words.map((word, at) => ({
    word,
    x: at % 2 ? reach : -reach,
    y: (at - 1.5) * ROW * unit,
    px,
    align: at % 2 ? "right" : "left",
  }));
}

export const goldDrift: FilmLook = {
  id: "gold-drift",
  name: "Gold Drift",
  fonts: [face(100)],
  draw: (frame) => {
    const context = frame.context;
    const cluster = clusters(frame.lines, frame.rand).find(
      (one) => frame.time >= one.start && frame.time < one.end,
    );
    if (!cluster) return;
    const unit = frame.unit * frame.size;
    const growth = Math.min(1 + GROWTH * (frame.time - cluster.start), MOST_GROWTH);
    const placed = arrange(context, cluster, unit);
    let widest = 0;
    for (const item of placed) {
      context.font = face(item.px);
      const width = context.measureText(item.word.text).width;
      const reach =
        item.align === "center" ? width / 2 : item.align === "left" ? item.x + width : width - item.x;
      widest = Math.max(widest, Math.abs(reach));
    }
    const scale = growth * Math.min(1, (0.48 * frame.width) / (widest * MOST_GROWTH));
    for (const item of placed) {
      if (frame.time < item.word.start) continue;
      paint(context, item.word.text, frame.width / 2 + item.x * scale, frame.height / 2 + item.y * scale, {
        font: face(item.px),
        color: GOLD,
        align: item.align,
        scaleX: scale,
        scaleY: scale,
      });
    }
  },
};
