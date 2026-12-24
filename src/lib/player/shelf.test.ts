import { describe, expect, it } from "vitest";
import type { Album, Track } from "@shared/contract";
import { shelfOf, trioOf } from "./shelf";

function song(id: string, artworkUrl: string | null = `${id}.jpg`): Track {
  return {
    id,
    source: "ytmusic",
    title: id,
    artist: "",
    album: "",
    artworkUrl,
    durationMs: 0,
    explicit: false,
  };
}

function record(id: string): Album {
  return { id, title: id, year: null, kind: "album", artworkUrl: `${id}.jpg` };
}

const ids = (items: { id: string }[]) => items.map((item) => item.id);

describe("shelf", () => {
  it("shows the albums when there are any", () => {
    expect(ids(shelfOf([record("a")], [song("x")], null))).toEqual(["a"]);
  });

  it("falls back to the queue without the playing song", () => {
    const queue = [song("now"), song("x"), song("y")];
    expect(ids(shelfOf([], queue, song("now")))).toEqual(["song:x", "song:y"]);
  });

  it("drops repeated songs and covers but keeps songs without a cover", () => {
    const queue = [song("x"), song("x"), song("y", "x.jpg"), song("z", null), song("w", null)];
    expect(ids(shelfOf([], queue, null))).toEqual(["song:x", "song:z", "song:w"]);
  });
});

describe("trio", () => {
  it("fills missing albums with songs", () => {
    expect(ids(trioOf([record("a")], [song("x"), song("y")], song("now")))).toEqual([
      "a",
      "song:x",
      "song:y",
    ]);
  });

  it("puts the playing song in the middle of two", () => {
    expect(ids(trioOf([], [song("x"), song("y")], song("now")))).toEqual(["song:x", "song:now", "song:y"]);
  });

  it("shows only the playing song when nothing else is known", () => {
    expect(ids(trioOf([], [], song("now")))).toEqual(["song:now"]);
    expect(trioOf([], [], null)).toEqual([]);
  });
});
