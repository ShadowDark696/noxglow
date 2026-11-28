<script lang="ts">
  import type { LyricLine } from "@shared/contract";
  import { onMount } from "svelte";
  import { seeded, toFilmLines, type FilmLook } from "./kit";

  interface Props {
    look: FilmLook;
    lines: LyricLine[];
    positionMs: number;
    size?: number;
  }

  let { look, lines, positionMs, size = 1 }: Props = $props();
  let canvas: HTMLCanvasElement;
  const filmLines = $derived(toFilmLines(lines));
  const rand = $derived(seeded(look.id));

  onMount(() => {
    const context = canvas.getContext("2d");
    if (!context) return;
    let frame = requestAnimationFrame(function draw() {
      const ratio = window.devicePixelRatio || 1;
      const width = canvas.clientWidth;
      const height = canvas.clientHeight;
      if (canvas.width !== Math.round(width * ratio) || canvas.height !== Math.round(height * ratio)) {
        canvas.width = Math.round(width * ratio);
        canvas.height = Math.round(height * ratio);
      }
      context.setTransform(ratio, 0, 0, ratio, 0, 0);
      context.clearRect(0, 0, width, height);
      look.draw({
        time: positionMs / 1000,
        width,
        height,
        unit: Math.min(width, height),
        size,
        lines: filmLines,
        context,
        rand,
      });
      frame = requestAnimationFrame(draw);
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<canvas bind:this={canvas}></canvas>

<style>
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
</style>
