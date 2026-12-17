<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import type { Snippet } from "svelte";
  import { scaled } from "@/lib/stores/viewport.svelte";
  import Icon from "./Icon.svelte";
  import { sideScroll } from "./sideScroll";

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();

  let row = $state<HTMLDivElement>();
  let canLeft = $state(false);
  let canRight = $state(false);

  function measure(): void {
    if (!row) return;
    canLeft = row.scrollLeft > 1;
    canRight = row.scrollLeft + row.clientWidth < row.scrollWidth - 1;
  }

  function nudge(direction: number): void {
    row?.scrollBy({ left: direction * row.clientWidth * 0.8, behavior: "smooth" });
  }

  $effect(() => {
    if (!row) return;
    const observer = new ResizeObserver(measure);
    observer.observe(row);
    measure();
    return () => observer.disconnect();
  });
</script>

<div class="rail">
  <div class="row" bind:this={row} use:sideScroll onscroll={measure}>
    {@render children()}
  </div>
  {#if canLeft}
    <button type="button" class="arrow left" aria-label={t("scrollBack")} onclick={() => nudge(-1)}>
      <Icon name="chevron" size={scaled(16)} />
    </button>
  {/if}
  {#if canRight}
    <button type="button" class="arrow right" aria-label={t("scrollOn")} onclick={() => nudge(1)}>
      <Icon name="chevron" size={scaled(16)} />
    </button>
  {/if}
</div>

<style>
  .rail {
    position: relative;
  }

  .row {
    display: grid;
    grid-auto-columns: calc(118 * var(--u, 1px));
    grid-auto-flow: column;
    gap: calc(14 * var(--u, 1px));
    overflow-x: auto;
    scrollbar-width: none;
    user-select: none;
    -webkit-user-select: none;
  }

  .arrow {
    position: absolute;
    top: calc(59 * var(--u, 1px));
    z-index: 2;
    display: grid;
    place-items: center;
    width: calc(30 * var(--u, 1px));
    height: calc(30 * var(--u, 1px));
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: rgba(20, 20, 24, 0.82);
    box-shadow:
      0 2px 10px rgba(0, 0, 0, 0.45),
      inset 0 0 0 1px rgba(255, 255, 255, 0.12);
    color: #fff;
    cursor: pointer;
    opacity: 0;
    translate: 0 -50%;
    transition:
      opacity 160ms ease,
      background 160ms ease;
  }

  .rail:hover .arrow {
    opacity: 1;
  }

  .arrow:hover {
    background: rgba(40, 40, 46, 0.95);
  }

  .left {
    left: calc(-6 * var(--u, 1px));
    rotate: 180deg;
  }

  .right {
    right: calc(-6 * var(--u, 1px));
  }
</style>
