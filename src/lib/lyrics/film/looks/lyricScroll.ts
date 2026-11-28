import { lerp, paint, type FilmLook } from "../kit";
import { onBoard, rowsFor, scrollRows, type ListStyle } from "../list";

const style: ListStyle = {
  font: (px) => `700 ${px}px Montserrat`,
  size: 28.3,
  pitch: 47.6,
  x: 256,
  y: 252.2,
  before: 2,
  after: 2,
  fill: 384,
  limit: 481,
  read: 1.5,
  rowCase: "typed",
  wrap: true,
};

export const lyricScroll: FilmLook = {
  id: "lyric-scroll",
  name: "Lyric Scroll",
  fonts: [style.font(100)],
  draw: (frame) => {
    const rows = rowsFor(frame, style);
    onBoard(frame, (context) => {
      scrollRows(context, frame.time, style, rows, ({ row, place, ride, type }) => {
        const focus = place === 0 ? ride : place === 1 ? 1 - ride : 0;
        const grow = lerp(1, style.read, focus);
        paint(context, row.text, 0, 0, {
          font: style.font(type),
          alpha: lerp(0.5, 1, focus),
          scaleX: grow,
          scaleY: grow,
        });
      });
    });
  },
};
