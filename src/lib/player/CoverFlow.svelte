<script lang="ts">
  import { animate } from "motion";
  import { playAlbum } from "@/lib/ipc/client";
  import { library } from "@/lib/stores/library.svelte";
  import { togglePanel, ui } from "@/lib/stores/ui.svelte";
  import { clamp } from "@/lib/time";
  import Cover from "@/lib/ui/Cover.svelte";
  import IconButton from "@/lib/ui/IconButton.svelte";

  interface Props {
    visibleCount?: number;
    cardSize?: number;
    showTools?: boolean;
  }

  let { visibleCount = 5, cardSize = 220, showTools = true }: Props = $props();

  let position = $state(0);
  let target = 0;
  let stopSpring: { stop: () => void } | null = null;
  let dragStartX = 0;
  let dragStartPosition = 0;
  let isDragging = false;
  let hasDragged = false;

  const albums = $derived(library.albums);
  const half = $derived(Math.floor(visibleCount / 2));
  const lastIndex = $derived(Math.max(0, albums.length - 1));
  const activeIndex = $derived(clamp(Math.round(position), 0, lastIndex));

  let hasCentered = false;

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
    position = clamp(dragStartPosition - delta / (cardSize * 0.55), 0, lastIndex);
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

  function cardStyle(index: number): string {
    const offset = clamp(index - position, -half - 1, half + 1);
    const spread = Math.abs(offset);
    const side = Math.sign(offset);
    const x = offset * cardSize * 0.72 + side * Math.min(spread, 1) * cardSize * 0.16;
    const scale = 1.06 - Math.min(spread, 2) * 0.13;
    const rotate = -side * Math.min(spread, 1) * 26;
    const opacity = spread > half + 0.5 ? 0 : 1 - Math.max(0, spread - 1.2) * 0.4;
    return `transform: translateX(${x}px) translateZ(${-spread * 90}px) rotateY(${rotate}deg) scale(${scale}); opacity: ${opacity}; z-index: ${100 - Math.round(spread * 10)};`;
  }
</script>

<div class="flow" style:--card="{cardSize}px">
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
    {#each albums as album, index (album.id)}
      <button
        class="card"
        class:center={index === activeIndex}
        style="{cardStyle(index)} --art: url('{album.artworkUrl}')"
        onclick={() => activate(index)}
        aria-label={album.title}
      >
        <Cover url={album.artworkUrl || null} title={album.title} radius={14} />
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
          name="search"
          label="Search"
          size={18}
          isActive={ui.panel === "search"}
          onclick={() => togglePanel("search")}
        />
        <IconButton
          name="queue"
          label="Queue"
          size={18}
          isActive={ui.panel === "queue"}
          onclick={() => togglePanel("queue")}
        />
        <IconButton
          name="equalizer"
          label="EQ"
          size={18}
          isActive={ui.panel === "equalizer"}
          onclick={() => togglePanel("equalizer")}
        />
      </div>
    {/if}
  </div>
</div>

<style>
  .flow {
    width: 100%;
    user-select: none;
  }

  .stage {
    position: relative;
    height: calc(var(--card) * 1.42);
    perspective: 1300px;
    transform-style: preserve-3d;
    outline: none;
    touch-action: pan-y;
  }

  .card {
    position: absolute;
    top: 0;
    left: 50%;
    display: grid;
    gap: 8px;
    width: var(--card);
    margin-left: calc(var(--card) / -2);
    padding: 9px 9px 12px;
    overflow: hidden;
    border: 1px solid rgba(255, 255, 255, 0.2);
    border-radius: 24px;
    background: rgba(12, 10, 14, 0.5);
    color: var(--np-light);
    font: inherit;
    text-align: center;
    cursor: pointer;
    will-change: transform;
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.4),
      inset 0 -1px 1px rgba(255, 255, 255, 0.1),
      0 26px 40px -18px rgba(0, 0, 0, 0.7);
  }

  .card::before {
    content: "";
    position: absolute;
    inset: -30px;
    z-index: -1;
    background-image: var(--art);
    background-size: cover;
    background-position: center;
    filter: blur(26px) saturate(1.5) brightness(0.55);
  }

  .card.center {
    border-color: rgba(255, 255, 255, 0.38);
    box-shadow:
      inset 0 1px 1px rgba(255, 255, 255, 0.6),
      inset 0 -1px 1px rgba(255, 255, 255, 0.18),
      0 0 34px -6px var(--np-accent),
      0 26px 40px -18px rgba(0, 0, 0, 0.7);
  }

  .caption {
    display: grid;
    gap: 1px;
  }

  .caption b {
    overflow: hidden;
    font-size: 16px;
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .caption i {
    font-size: 13px;
    font-style: normal;
    opacity: 0.7;
  }

  .strip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: var(--space-3);
  }

  .dots {
    display: flex;
    gap: 9px;
  }

  .tools {
    display: flex;
    gap: var(--space-1);
  }

  .dot {
    width: 9px;
    height: 9px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.4);
    cursor: pointer;
  }

  .dot.on {
    background: #fff;
  }
</style>
