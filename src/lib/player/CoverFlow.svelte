<script lang="ts">
  import { animate } from "motion";
  import { playAlbum } from "@/lib/ipc/client";
  import { library } from "@/lib/stores/library.svelte";
  import { clamp } from "@/lib/time";
  import Cover from "@/lib/ui/Cover.svelte";

  interface Props {
    visibleCount?: number;
    cardSize?: number;
  }

  let { visibleCount = 5, cardSize = 220 }: Props = $props();

  let position = $state(0);
  let target = 0;
  let stopSpring: { stop: () => void } | null = null;
  let dragStartX = 0;
  let dragStartTarget = 0;
  let isDragging = false;

  const albums = $derived(library.albums);
  const half = $derived(Math.floor(visibleCount / 2));
  const activeIndex = $derived(clamp(Math.round(position), 0, Math.max(0, albums.length - 1)));

  function goTo(index: number): void {
    target = clamp(index, 0, Math.max(0, albums.length - 1));
    stopSpring?.stop();
    stopSpring = animate(position, target, {
      type: "spring",
      stiffness: 220,
      damping: 26,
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
    dragStartX = event.clientX;
    dragStartTarget = position;
    stopSpring?.stop();
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  }

  function onPointerMove(event: PointerEvent): void {
    if (!isDragging) return;
    position = clamp(
      dragStartTarget - (event.clientX - dragStartX) / (cardSize * 0.5),
      0,
      Math.max(0, albums.length - 1),
    );
  }

  function onPointerUp(event: PointerEvent): void {
    if (!isDragging) return;
    isDragging = false;
    const moved = Math.abs(event.clientX - dragStartX);
    if (moved < 4) return;
    goTo(Math.round(position));
  }

  function activate(index: number): void {
    if (index !== activeIndex) {
      goTo(index);
      return;
    }
    const album = albums[index];
    if (album) playAlbum(album.id, "auto");
  }

  function cardStyle(index: number): string {
    const offset = index - position;
    const clamped = clamp(offset, -half - 1, half + 1);
    const side = Math.sign(clamped);
    const spread = Math.abs(clamped);
    const x = clamped * cardSize * 0.62;
    const scale = 1 - Math.min(spread, 2) * 0.16;
    const rotate = -side * Math.min(spread, 1) * 42;
    const opacity = Math.abs(offset) > half + 0.5 ? 0 : 1 - Math.max(0, spread - 1) * 0.35;
    return `transform: translateX(${x}px) translateZ(${-spread * 70}px) rotateY(${rotate}deg) scale(${scale}); opacity: ${opacity}; z-index: ${100 - Math.round(spread * 10)};`;
  }
</script>

<div
  class="flow"
  style:height="{cardSize + 90}px"
  style:--card-half="{cardSize / 2}px"
  role="listbox"
  tabindex="0"
  aria-label="Albums"
  onwheel={onWheel}
  onkeydown={onKey}
  onpointerdown={onPointerDown}
  onpointermove={onPointerMove}
  onpointerup={onPointerUp}
>
  <div class="stage">
    {#each albums as album, index (album.id)}
      <button
        class="card"
        style="{cardStyle(index)} width: {cardSize}px;"
        onclick={() => activate(index)}
        aria-label={album.title}
      >
        <Cover url={album.artworkUrl || null} title={album.title} radius={18} />
      </button>
    {/each}
  </div>
  <div class="caption">
    <strong>{albums[activeIndex]?.title ?? ""}</strong>
    <span>{albums[activeIndex]?.year ?? ""}</span>
  </div>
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
</div>

<style>
  .flow {
    position: relative;
    width: 100%;
    outline: none;
    touch-action: pan-y;
    user-select: none;
  }

  .stage {
    position: relative;
    height: calc(100% - 70px);
    perspective: 1100px;
    transform-style: preserve-3d;
  }

  .card {
    position: absolute;
    top: 0;
    left: 50%;
    margin-left: calc(var(--card-half, 110px) * -1);
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
    will-change: transform;
    box-shadow: 0 24px 40px -16px rgba(0, 0, 0, 0.6);
    border-radius: 18px;
    font-size: 40px;
  }

  .caption {
    display: grid;
    justify-items: center;
    margin-top: var(--space-3);
    gap: 2px;
  }

  .caption span {
    font-size: 12px;
    opacity: 0.7;
  }

  .dots {
    display: flex;
    justify-content: center;
    gap: 6px;
    margin-top: var(--space-2);
  }

  .dot {
    width: 6px;
    height: 6px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.35);
    cursor: pointer;
  }

  .dot.on {
    background: var(--np-accent);
  }
</style>
