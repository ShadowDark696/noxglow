<script lang="ts">
  import { animate } from "motion";
  import { playAlbum } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { library } from "@/lib/stores/library.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { togglePanel, ui } from "@/lib/stores/ui.svelte";
  import { scaled, viewport } from "@/lib/stores/viewport.svelte";
  import { clamp } from "@/lib/time";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";

  interface Props {
    visibleCount?: number;
    cardSize?: number;
    showTools?: boolean;
  }

  let { visibleCount = 5, cardSize = 192, showTools = true }: Props = $props();

  const NEAR_OFFSET = 156;
  const FAR_STEP = 98;

  let position = $state(0);
  let target = 0;
  let stopSpring: { stop: () => void } | null = null;
  let dragStartX = 0;
  let dragStartPosition = 0;
  let isDragging = false;
  let hasDragged = false;
  let hasCentered = false;

  const albums = $derived(library.albums);
  const half = $derived(Math.floor(visibleCount / 2));
  const lastIndex = $derived(Math.max(0, albums.length - 1));
  const activeIndex = $derived(clamp(Math.round(position), 0, lastIndex));
  const ratio = $derived(cardSize / 192);

  $effect(() => {
    if (hasCentered || albums.length === 0) return;
    hasCentered = true;
    position = Math.min(2, lastIndex);
    target = position;
  });

  function goTo(index: number): void {
    target = clamp(index, 0, lastIndex);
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
    position = clamp(dragStartPosition - delta / (NEAR_OFFSET * viewport.unit * ratio), 0, lastIndex);
  }

  function onPointerUp(): void {
    if (!isDragging) return;
    isDragging = false;
    if (hasDragged) goTo(Math.round(position));
  }

  function activate(index: number): void {
    if (hasDragged) return;
    if (index !== activeIndex) return goTo(index);
    const album = albums[index];
    if (album) playAlbum(album.id, "auto");
  }

  const ghosts = [0, 1, 2, 3, 4];

  function cardStyle(index: number, at: number = position): string {
    const offset = clamp(index - at, -half - 1, half + 1);
    const spread = Math.abs(offset);
    const side = Math.sign(offset);
    const distance = spread <= 1 ? spread * NEAR_OFFSET : NEAR_OFFSET + (spread - 1) * FAR_STEP;
    const x = side * distance * ratio * viewport.unit;
    const scale = 1 - Math.min(spread, 2) * 0.19;
    const rotate = -side * (Math.min(spread, 1) * 19 + Math.max(0, spread - 1) * 5);
    const depth = -spread * 60 * viewport.unit;
    const opacity = spread > half + 0.5 ? 0 : 1 - Math.max(0, spread - 1.3) * 0.5;
    return `transform: translateX(${x}px) translateZ(${depth}px) rotateY(${rotate}deg) scale(${scale}); opacity: ${opacity}; z-index: ${100 - Math.round(spread * 10)};`;
  }
</script>

<div class="flow" style:--card-u={cardSize}>
  <div
    class="stage"
    role="listbox"
    tabindex="0"
    aria-label="Albums"
    onwheel={onWheel}
    onkeydown={onKey}
    onpointerdown={onPointerDown}
    onpointermove={onPointerMove}
    onpointerup={onPointerUp}
    onpointerleave={onPointerUp}
  >
    {#if albums.length === 0}
      {#each ghosts as ghost (ghost)}
        <div class="card ghost" class:center={ghost === 2} style={cardStyle(ghost, 2)}>
          {#if ghost === 2 && nowPlaying.track}
            <Cover url={nowPlaying.track.artworkUrl} title={nowPlaying.track.title} radius={scaled(12)} />
            <span class="caption">
              <b>{nowPlaying.track.title}</b>
              <i>{nowPlaying.track.artist}</i>
            </span>
          {:else}
            <div class="ghost-art"><Icon name="music" size={scaled(ghost === 2 ? 44 : 34)} /></div>
            <span class="caption">
              <b>{ghost === 2 ? t("nothingPlaying") : ""}</b>
              <i>{ghost === 2 ? t("emptyHint") : ""}</i>
            </span>
          {/if}
        </div>
      {/each}
    {/if}
    {#each albums as album, index (album.id)}
      <button
        class="card"
        class:center={index === activeIndex}
        style="{cardStyle(index)} --art: url('{album.artworkUrl}')"
        onclick={() => activate(index)}
        aria-label={album.title}
      >
        <Cover url={album.artworkUrl || null} title={album.title} radius={scaled(12)} />
        <span class="caption">
          <b>{album.title}</b>
          <i>{album.year ?? ""} · {album.kind}</i>
        </span>
      </button>
    {/each}
  </div>
  <div class="strip">
    <div class="dots">
      {#each albums as album, index (album.id)}
        <button
          class="dot"
          class:on={index === activeIndex}
          aria-label={album.title}
          onclick={() => goTo(index)}
        ></button>
      {/each}
    </div>
    {#if showTools}
      <div class="tools">
        <IconButton
          name="queue"
          label="Queue"
          size={scaled(15)}
          isActive={ui.panel === "queue"}
          onclick={() => togglePanel("queue")}
        />
        <IconButton
          name="equalizer"
          label="EQ"
          size={scaled(15)}
          isActive={ui.panel === "equalizer"}
          onclick={() => togglePanel("equalizer")}
        />
      </div>
    {/if}
  </div>
</div>

<style>
  .ghost {
    cursor: default;
    pointer-events: none;
    background: rgba(255, 255, 255, 0.08);
    -webkit-backdrop-filter: blur(18px) saturate(1.3);
    backdrop-filter: blur(18px) saturate(1.3);
  }

  .ghost-art {
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    border-radius: calc(12 * var(--u, 1px));
    background: linear-gradient(145deg, rgba(255, 255, 255, 0.22), rgba(255, 255, 255, 0.05));
    color: rgba(255, 255, 255, 0.7);
  }

  .flow {
    width: 100%;
    user-select: none;
  }

  .stage {
    position: relative;
    height: calc(var(--card-u) * 1.27 * var(--u, 1px));
    perspective: calc(1000 * var(--u, 1px));
    transform-style: preserve-3d;
    outline: none;
    touch-action: pan-y;
  }

  .card {
    position: absolute;
    top: 0;
    left: 50%;
    display: grid;
    gap: calc(7 * var(--u, 1px));
    width: calc(var(--card-u) * var(--u, 1px));
    margin-left: calc(var(--card-u) * var(--u, 1px) / -2);
    padding: calc(8 * var(--u, 1px)) calc(8 * var(--u, 1px)) calc(10 * var(--u, 1px));
    overflow: hidden;
    border: 1px solid rgba(255, 255, 255, 0.22);
    border-radius: calc(20 * var(--u, 1px));
    background: rgba(12, 10, 14, 0.45);
    color: var(--np-light);
    font: inherit;
    text-align: center;
    cursor: pointer;
    will-change: transform;
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.45),
      inset 0 -1px 1px rgba(255, 255, 255, 0.12),
      0 calc(18 * var(--u, 1px)) calc(30 * var(--u, 1px)) calc(-14 * var(--u, 1px)) rgba(0, 0, 0, 0.7);
  }

  .card::before {
    content: "";
    position: absolute;
    inset: -30px;
    z-index: -1;
    background-image: var(--art);
    background-size: cover;
    background-position: center;
    filter: blur(24px) saturate(1.4) brightness(0.6);
  }

  .card.center {
    border-color: rgba(255, 255, 255, 0.4);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.65),
      inset 0 -1px 1px rgba(255, 255, 255, 0.2),
      0 calc(18 * var(--u, 1px)) calc(30 * var(--u, 1px)) calc(-14 * var(--u, 1px)) rgba(0, 0, 0, 0.7);
  }

  .caption {
    display: grid;
    gap: 1px;
  }

  .caption b {
    overflow: hidden;
    font-size: calc(13.5 * var(--u, 1px));
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .caption i {
    font-size: calc(11.5 * var(--u, 1px));
    font-style: normal;
    opacity: 0.72;
  }

  .strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: calc(24 * var(--u, 1px));
  }

  .dots {
    display: flex;
    gap: calc(7 * var(--u, 1px));
  }

  .tools {
    display: flex;
  }

  .dot {
    width: calc(7 * var(--u, 1px));
    height: calc(7 * var(--u, 1px));
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.4);
    cursor: pointer;
  }

  .dot.on {
    width: calc(20 * var(--u, 1px));
    border-radius: 999px;
    background: var(--nx-gradient);
  }
</style>
