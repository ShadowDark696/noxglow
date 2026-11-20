<script lang="ts">
  import type { SourceId } from "@shared/contract";
  import { findSourceStyle } from "./sources";

  interface Props {
    id: SourceId;
    size: number;
  }

  let { id, size }: Props = $props();

  const style = $derived(findSourceStyle(id));
</script>

<span
  class="badge"
  class:plated={style.plate !== null}
  style:width="{size}px"
  style:height="{size}px"
  style:background={style.plate ?? "none"}
>
  {#if style.backing}
    <i class="backing" class:round={style.isBackingRound} style:background={style.backing}></i>
  {/if}
  <svg
    viewBox="0 0 24 24"
    width="{style.glyphScale * 100}%"
    height="{style.glyphScale * 100}%"
    fill={style.isStroke ? "none" : style.glyphColor}
    stroke={style.isStroke ? style.glyphColor : "none"}
    stroke-width="2"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    {#each style.glyph as path (path)}<path d={path} />{/each}
  </svg>
</span>

<style>
  .badge {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
  }

  .plated {
    border-radius: 24%;
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.35),
      0 1px 3px rgba(0, 0, 0, 0.35);
  }

  .backing {
    position: absolute;
    inset: 16%;
    border-radius: 18%;
  }

  .backing.round {
    border-radius: 50%;
  }

  svg {
    position: relative;
  }
</style>
