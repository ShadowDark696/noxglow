<script lang="ts">
  import type { Sticker, StickerSpot } from "@shared/contract";
  import { onDestroy, onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { loadStickers, saveSticker, stickers } from "@/lib/stores/stickers.svelte";
  import { createSpinQueue } from "./stickerSpin";

  interface Props {
    spots: StickerSpot[];
  }

  let { spots }: Props = $props();

  type Mode = "move" | "resize";

  const MIN_SIZE = 0.04;
  const MAX_SIZE = 0.6;

  let drag = $state<{ mode: Mode; x: number; y: number; start: Sticker } | null>(null);
  let overrides = $state<Record<string, Sticker>>({});

  const spins = createSpinQueue((sticker) => {
    saveSticker(sticker).then(() => release(sticker.id));
  });

  const visible = $derived(stickers.items.filter((item) => spots.includes(item.spot)));

  onMount(() => {
    if (!stickers.loaded) loadStickers();
  });

  onDestroy(() => spins.flush());

  function shown(sticker: Sticker): Sticker {
    return overrides[sticker.id] ?? sticker;
  }

  function clamp(value: number, min: number, max: number): number {
    return Math.min(max, Math.max(min, value));
  }

  function hold(sticker: Sticker): void {
    overrides = { ...overrides, [sticker.id]: sticker };
  }

  function release(id: string): void {
    if (drag?.start.id === id) return;
    const { [id]: removed, ...rest } = overrides;
    if (removed) overrides = rest;
  }

  function begin(event: PointerEvent, sticker: Sticker, mode: Mode): void {
    event.preventDefault();
    event.stopPropagation();
    drag = { mode, x: event.clientX, y: event.clientY, start: { ...shown(sticker) } };
    hold(drag.start);
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", cancel);
  }

  function move(event: PointerEvent): void {
    if (!drag) return;
    const dx = (event.clientX - drag.x) / window.innerWidth;
    const dy = (event.clientY - drag.y) / window.innerHeight;
    if (drag.mode === "move") {
      const x = clamp(drag.start.x + dx, 0.02, 0.98);
      const y = clamp(drag.start.y + dy, 0.02, 0.98);
      hold({ ...drag.start, x, y });
      return;
    }
    hold({ ...drag.start, size: clamp(drag.start.size + dx * 1.4, MIN_SIZE, MAX_SIZE) });
  }

  function end(): void {
    const id = drag?.start.id;
    const done = id ? overrides[id] : undefined;
    stop();
    if (!id || !done) return;
    saveSticker(done).then(() => release(id));
  }

  function cancel(): void {
    const id = drag?.start.id;
    stop();
    if (id) release(id);
  }

  function stop(): void {
    drag = null;
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", end);
    window.removeEventListener("pointercancel", cancel);
  }

  function spin(event: WheelEvent, sticker: Sticker): void {
    event.preventDefault();
    hold(spins.push(shown(sticker), event.deltaY > 0 ? 4 : -4));
  }
</script>

{#if visible.length > 0}
  <div class="layer" aria-label={t("stickers")}>
    {#each visible as item (item.id)}
      {@const current = shown(item)}
      <div
        class="sticker"
        class:held={drag?.start.id === item.id}
        style:left={`${current.x * 100}%`}
        style:top={`${current.y * 100}%`}
        style:width={`${current.size * 100}%`}
        style:transform={`translate(-50%, -50%) rotate(${current.angle}deg)`}
        onpointerdown={(event) => begin(event, item, "move")}
        onwheel={(event) => spin(event, item)}
        role="presentation"
      >
        <img src={stickers.urls[item.id] ?? ""} alt="" draggable="false" />
        <button
          type="button"
          class="handle"
          aria-label={t("size")}
          onpointerdown={(event) => begin(event, item, "resize")}
        ></button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .layer {
    position: fixed;
    inset: 0;
    z-index: 8;
    pointer-events: none;
  }

  .sticker {
    position: absolute;
    transform-origin: center;
    pointer-events: auto;
    cursor: grab;
    touch-action: none;
    filter: drop-shadow(0 10px 18px rgba(0, 0, 0, 0.35));
    transition: filter 220ms var(--ease-out);
  }

  .sticker.held {
    cursor: grabbing;
    filter: drop-shadow(0 16px 26px rgba(0, 0, 0, 0.5));
  }

  img {
    display: block;
    width: 100%;
    height: auto;
    user-select: none;
  }

  .handle {
    position: absolute;
    right: -7px;
    bottom: -7px;
    width: 14px;
    height: 14px;
    padding: 0;
    border: 2px solid rgba(255, 255, 255, 0.9);
    border-radius: 50%;
    background: oklch(from var(--np-accent) 0.7 max(c, 0.12) h);
    cursor: nwse-resize;
    opacity: 0;
    transition: opacity 200ms var(--ease-out);
  }

  .sticker:hover .handle,
  .sticker.held .handle {
    opacity: 1;
  }
</style>
