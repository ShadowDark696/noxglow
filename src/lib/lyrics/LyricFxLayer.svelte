<script lang="ts">
  import { onMount } from "svelte";
  import { LyricFx, type LyricFxMode } from "@/lib/gl/lyricFx";

  let { mode }: { mode: LyricFxMode } = $props();

  let host: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let fx: LyricFx | undefined;

  onMount(() => {
    fx = new LyricFx(canvas, mode);
    const observer = new ResizeObserver(([entry]) => {
      if (entry) fx?.resize(entry.contentRect.width, entry.contentRect.height);
    });
    observer.observe(host);
    fx.start();
    return () => {
      observer.disconnect();
      fx?.destroy();
      fx = undefined;
    };
  });

  $effect(() => {
    fx?.setMode(mode);
  });
</script>

<div class="fx" bind:this={host} aria-hidden="true"><canvas bind:this={canvas}></canvas></div>

<style>
  .fx {
    position: absolute;
    inset: 0;
    pointer-events: none;
    z-index: 2;
    mask-image: radial-gradient(ellipse at center, #000 40%, transparent 78%);
  }

  .fx canvas {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
