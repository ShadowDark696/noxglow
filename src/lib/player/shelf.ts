import type { Album, Track } from "@shared/contract";

export interface ShelfItem {
  id: string;
  title: string;
  artworkUrl: string | null;
  album: Album | null;
  track: Track | null;
}

function fromAlbum(album: Album): ShelfItem {
  return { id: album.id, title: album.title, artworkUrl: album.artworkUrl || null, album, track: null };
}

function fromTrack(track: Track): ShelfItem {
  return {
    id: `song:${track.id}`,
    title: track.title,
    artworkUrl: track.artworkUrl,
    album: null,
    track,
  };
}

export function songShelf(upNext: Track[], current: Track | null): ShelfItem[] {
  const seen = new Set([current?.id, current?.artworkUrl]);
  const songs: ShelfItem[] = [];
  for (const track of upNext) {
    const art = track.artworkUrl || track.id;
    if (seen.has(track.id) || seen.has(art)) continue;
    seen.add(track.id);
    seen.add(art);
    songs.push(fromTrack(track));
  }
  return songs;
}

export function shelfOf(albums: Album[], upNext: Track[], current: Track | null): ShelfItem[] {
  return albums.length > 0 ? albums.map(fromAlbum) : songShelf(upNext, current);
}

export function trioOf(albums: Album[], upNext: Track[], current: Track | null): ShelfItem[] {
  const filled = [...albums.slice(0, 3).map(fromAlbum), ...songShelf(upNext, current)].slice(0, 3);
  if (filled.length === 3 || !current) return filled;
  const playing = fromTrack(current);
  return filled.length === 2 ? [filled[0]!, playing, filled[1]!] : [playing, ...filled];
}
