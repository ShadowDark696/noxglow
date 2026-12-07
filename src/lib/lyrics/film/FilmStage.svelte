<script lang="ts">
  import { FilmFx } from "./fx";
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
  let redraw = () => {};

  onMount(() => {
    const context = canvas.getContext("2d");
    if (!context) return;
    let fx: FilmFx | null = null;
    let paper: HTMLCanvasElement | null = null;
    let frame = 0;
    const draw = () => {
      frame = 0;
      const ratio = window.devicePixelRatio || 1;
      const width = canvas.clientWidth;
      const height = canvas.clientHeight;
      if (canvas.width !== Math.round(width * ratio) || canvas.height !== Math.round(height * ratio)) {
        canvas.width = Math.round(width * ratio);
        canvas.height = Math.round(height * ratio);
      }
      const effects = look.effects;
      if (effects?.length && !fx) {
        fx = new FilmFx();
        paper = document.createElement("canvas");
      }
      const useFx = Boolean(effects?.length && fx && paper);
      if (useFx && (paper!.width !== canvas.width || paper!.height !== canvas.height)) {
        paper!.width = canvas.width;
        paper!.height = canvas.height;
      }
      const target = useFx ? paper!.getContext("2d")! : context;
      target.setTransform(ratio, 0, 0, ratio, 0, 0);
      target.clearRect(0, 0, width, height);
      const filmFrame = {
        time: positionMs / 1000,
        width,
        height,
        unit: Math.min(width, height),
        size,
        lines: filmLines,
        context: target,
        rand,
      };
      look.draw(filmFrame);
      if (useFx) {
        fx!.run(paper!, effects!, filmFrame);
        context.setTransform(1, 0, 0, 1, 0, 0);
        context.clearRect(0, 0, canvas.width, canvas.height);
        context.drawImage(fx!.canvas, 0, 0);
      }
    };
    redraw = () => {
      if (frame === 0) frame = requestAnimationFrame(draw);
    };
    const observer = new ResizeObserver(() => redraw());
    observer.observe(canvas);
    redraw();
    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
      redraw = () => {};
    };
  });

  $effect(() => {
    void positionMs;
    void look;
    void filmLines;
    void rand;
    void size;
    redraw();
  });
</script>

<canvas bind:this={canvas} style:mix-blend-mode={look.blend ?? "normal"}></canvas>

<style>
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
</style>
