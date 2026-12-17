<script lang="ts">
  import { animate } from "motion";
  import type { Snippet } from "svelte";
  import { playAlbum, playTrack } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { library } from "@/lib/stores/library.svelte";
  import type { Track } from "@shared/contract";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { scaled, viewport } from "@/lib/stores/viewport.svelte";
  import { clamp } from "@/lib/time";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import PlayingAura from "./PlayingAura.svelte";
  import { albumSubtitle, cardStyle } from "./coverFlowLayout";

  interface Props {
    visibleCount?: number;
    cardSize?: number;
    tools?: Snippet;
  }

  let { visibleCount: fixedCount, cardSize = 192, tools }: Props = $props();

  const visibleCount = $derived(fixedCount ?? 2 * (settingsState.current?.player.sideCards ?? 2) + 1);

  let position = $state(0);
  let target = 0;
  let stopSpring: { stop: () => void } | null = null;
  let dragStartX = 0;
  let dragStartPosition = 0;
  let isDragging = false;
  let hasDragged = false;
  let hasCentered = false;

  interface FlowItem {
    id: string;
    artworkUrl: string | null;
    title: string;
    subtitle: string;
    play: (() => void) | null;
  }

  const albums = $derived(library.albums);
  const songs = $derived.by(() => {
    const queue = library.upNext.filter((song) => song.id !== nowPlaying.track?.id);
    const seen: string[] = [nowPlaying.track?.artworkUrl ?? ""];
    const fresh = queue.filter((song) => {
      const key = song.artworkUrl ?? song.id;
      if (seen.includes(key)) return false;
      seen.push(key);
      return true;
    });
    return [...fresh, ...queue.filter((song) => !fresh.includes(song))];
  });
  const isSongMode = $derived(
    albums.length === 0 ||
      nowPlaying.track?.source === "ytmusic" ||
      nowPlaying.track?.source === "soundcloud",
  );
  const items = $derived.by((): FlowItem[] => {
    if (!isSongMode) {
      return albums.map((album) => ({
        id: album.id,
        artworkUrl: album.artworkUrl || null,
        title: album.title,
        subtitle: albumSubtitle(album.year, album.kind),
        play: () => playAlbum(album.id, "auto"),
      }));
    }
    const track = nowPlaying.track;
    if (!track) return [];
    return [
      ...played.map((song) => ({
        id: `played:${song.id}`,
        artworkUrl: song.artworkUrl,
        title: song.title,
        subtitle: song.artist,
        play: () => playTrack(song),
      })),
      { id: track.id, artworkUrl: track.artworkUrl, title: track.title, subtitle: track.artist, play: null },
      ...songs.map((song) => ({
        id: song.id,
        artworkUrl: song.artworkUrl,
        title: song.title,
        subtitle: song.artist,
        play: () => playTrack(song),
      })),
    ];
  });
  const lastIndex = $derived(Math.max(0, items.length - 1));
  const isRing = $derived(!isSongMode && items.length > visibleCount);
  const activeIndex = $derived(
    isRing ? wrapIndex(Math.round(position)) : clamp(Math.round(position), 0, lastIndex),
  );

  function wrapIndex(index: number): number {
    const count = Math.max(items.length, 1);
    return ((index % count) + count) % count;
  }

  function offsetOf(index: number): number {
    const raw = index - position;
    if (!isRing) return raw;
    const count = items.length;
    return raw - count * Math.round(raw / count);
  }
  const geometry = $derived({
    half: Math.floor(visibleCount / 2),
    cardPx: cardSize * viewport.unit * viewport.player,
    tilt: settingsState.current?.player.tilt ?? 0.5,
  });
  const ghosts = [0, 1, 2, 3, 4];
  const PLAYED_KEY = "noxglow.played";

  function songKey(song: Track): string {
    return `${song.title}|${song.artist}`.toLowerCase().replace(/\s+/g, " ").trim();
  }

  function isSameSong(left: Track, right: Track): boolean {
    return left.id === right.id || songKey(left) === songKey(right);
  }

  function loadPlayed(): Track[] {
    try {
      const stored = JSON.parse(localStorage.getItem(PLAYED_KEY) ?? "[]");
      return Array.isArray(stored) ? stored.filter((song: Track) => song.artworkUrl).slice(-6) : [];
    } catch {
      return [];
    }
  }

  let played = $state<Track[]>(loadPlayed());
  let previousTrack: Track | null = null;

  $effect(() => {
    const track = nowPlaying.track;
    if (!isSongMode || track?.id === previousTrack?.id) return;
    const before = previousTrack;
    previousTrack = track;
    if (before && track) {
      const kept = played.filter((song) => !isSameSong(song, before) && !isSameSong(song, track));
      const keep = !isSameSong(before, track) && Boolean(before.artworkUrl);
      played = (keep ? [...kept, before] : kept).slice(-6);
      localStorage.setItem(PLAYED_KEY, JSON.stringify(played));
    } else if (track) {
      played = played.filter((song) => !isSameSong(song, track));
    }
    stopSpring?.stop();
    position = played.length;
    target = position;
  });

  $effect(() => {
    if (hasCentered || isSongMode || albums.length === 0) return;
    hasCentered = true;
    position = Math.min(2, lastIndex);
    target = position;
  });

  const RETURN_AFTER_MS = 8000;
  let returnTimer: ReturnType<typeof setTimeout> | undefined;

  function scheduleReturn(): void {
    clearTimeout(returnTimer);
    if (!isSongMode) return;
    returnTimer = setTimeout(() => {
      if (!isDragging && Math.round(target) !== played.length) goTo(played.length);
    }, RETURN_AFTER_MS);
  }

  function goTo(index: number): void {
    target = isRing ? index : clamp(index, 0, lastIndex);
    scheduleReturn();
    stopSpring?.stop();
    stopSpring = animate(position, target, {
      type: "spring",
      stiffness: 200,
      damping: 24,
      onUpdate: (value: number) => {
        position = value;
      },
    });
  }

  function onWheel(event: WheelEvent): void {
    event.preventDefault();
    goTo(Math.round(target) + Math.sign(event.deltaY || event.deltaX));
  }

  function onKey(event: KeyboardEvent): void {
    if (event.key === "ArrowRight") goTo(Math.round(target) + 1);
    if (event.key === "ArrowLeft") goTo(Math.round(target) - 1);
    if (event.key === "Enter") activate(activeIndex);
  }

  function onPointerDown(event: PointerEvent): void {
    isDragging = true;
    hasDragged = false;
    dragStartX = event.clientX;
    dragStartPosition = position;
    stopSpring?.stop();
  }

  function onPointerMove(event: PointerEvent): void {
    if (!isDragging) return;
    const delta = event.clientX - dragStartX;
    if (Math.abs(delta) > 6) hasDragged = true;
    const next = dragStartPosition - delta / (geometry.cardPx * 0.84);
    position = isRing ? next : clamp(next, 0, lastIndex);
  }

  function onPointerUp(): void {
    if (!isDragging) return;
    isDragging = false;
    if (hasDragged) goTo(Math.round(position));
  }

  function activate(index: number): void {
    if (hasDragged) return;
    if (index !== activeIndex) return goTo(isRing ? Math.round(position + offsetOf(index)) : index);
    items[index]?.play?.();
  }
</script>

<div class="flow" style:--card-u={cardSize}>
  <div
    class="stage"
    role="listbox"
    tabindex="0"
    aria-label={t("albums")}
    onwheel={onWheel}
    onkeydown={onKey}
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerup={onPointerUp}
    onpointerleave={onPointerUp}
  >
    {#if items.length === 0}
      {#each ghosts as ghost (ghost)}
        <div class="card ghost" class:center={ghost === 2} style={cardStyle(ghost - 2, geometry)}>
          <div class="ghost-art"><Icon name="music" size={scaled(ghost === 2 ? 44 : 34)} /></div>
          <span class="caption">
            <b>{ghost === 2 ? t("nothingPlaying") : ""}</b>
            <i></i>
          </span>
        </div>
      {/each}
    {/if}
    {#if items.length > 0}
      <PlayingAura />
    {/if}
    {#each items as item, index (item.id)}
      <button
        class="card"
        class:center={index === activeIndex}
        style={cardStyle(offsetOf(index), geometry)}
        onclick={() => activate(index)}
        aria-label={item.title}
      >
        <Cover url={item.artworkUrl} title={item.title} radius={scaled(13)} />
        <span class="caption">
          <b>{item.title}</b>
          <i>{item.subtitle}</i>
        </span>
      </button>
    {/each}
  </div>
  {#if tools}
    <div class="strip">
      <div class="dots">
        {#each items.slice(0, 12) as item, index (item.id)}
          <button
            class="dot"
            class:on={index === Math.min(activeIndex, 11)}
            aria-label={item.title}
            onclick={() => goTo(index)}
          ></button>
        {/each}
      </div>
      {@render tools()}
    </div>
  {/if}
</div>

<style>
  .flow {
    width: 100%;
    user-select: none;
  }

  .stage {
    position: relative;
    height: calc(var(--card-u) * 1.27 * var(--u, 1px));
    perspective: calc(1100 * var(--u, 1px));
    transform-style: preserve-3d;
    outline: none;
    touch-action: pan-y;
  }

  .card {
    position: absolute;
    top: 0;
    left: 50%;
    display: grid;
    align-content: start;
    gap: calc(8 * var(--u, 1px));
    width: calc(var(--card-u) * var(--u, 1px));
    margin-left: calc(var(--card-u) * var(--u, 1px) / -2);
    padding: calc(8 * var(--u, 1px)) calc(8 * var(--u, 1px)) calc(12 * var(--u, 1px));
    overflow: hidden;
    isolation: isolate;
    border: 0;
    border-radius: calc(20 * var(--u, 1px));
    background: rgba(20, 22, 24, 0.5);
    color: var(--np-light);
    font: inherit;
    text-align: center;
    cursor: pointer;
    will-change: transform;
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.16),
      inset 0 1px 1px rgba(255, 255, 255, 0.5),
      0 calc(20 * var(--u, 1px)) calc(34 * var(--u, 1px)) calc(-14 * var(--u, 1px)) rgba(0, 0, 0, 0.75);
  }

  .card::before {
    content: "";
    position: absolute;
    inset: -30px;
    z-index: -1;
    background-image: var(--art);
    background-size: cover;
    background-position: center bottom;
    filter: blur(22px) saturate(1.5) brightness(0.55);
  }

  .card.center {
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.24),
      inset 0 1.5px 1px rgba(255, 255, 255, 0.7),
      inset 0 -1px 1px rgba(255, 255, 255, 0.2),
      0 calc(24 * var(--u, 1px)) calc(40 * var(--u, 1px)) calc(-14 * var(--u, 1px)) rgba(0, 0, 0, 0.8);
  }

  .ghost {
    cursor: default;
    pointer-events: none;
    background: rgba(255, 255, 255, 0.08);
  }

  .ghost-art {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    border-radius: calc(13 * var(--u, 1px));
    background: linear-gradient(145deg, rgba(255, 255, 255, 0.22), rgba(255, 255, 255, 0.05));
    color: rgba(255, 255, 255, 0.7);
  }

  .caption {
    display: grid;
    gap: calc(1 * var(--u, 1px));
    padding: 0 calc(4 * var(--u, 1px));
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.4);
  }

  .caption b,
  .caption i {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .caption b {
    font-size: calc(var(--card-u) * 0.074 * var(--u, 1px));
    font-weight: 650;
    letter-spacing: -0.01em;
  }

  .caption i {
    font-size: calc(var(--card-u) * 0.062 * var(--u, 1px));
    font-style: normal;
    color: rgba(255, 255, 255, 0.7);
  }

  .strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: calc(34 * var(--u, 1px));
    padding: 0 calc(8 * var(--u, 1px));
  }

  .dots {
    display: flex;
    align-items: center;
    gap: calc(13 * var(--u, 1px));
  }

  .dot {
    width: calc(6 * var(--u, 1px));
    height: calc(6 * var(--u, 1px));
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.32);
    cursor: pointer;
    transition: transform var(--duration-fast) var(--ease-out);
  }

  .dot.on {
    background: #fff;
    transform: scale(1.45);
  }
</style>
