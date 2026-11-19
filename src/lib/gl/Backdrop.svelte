<script lang="ts">
  import { onMount } from "svelte";
  import { glassContext } from "@/lib/glass/glassContext";
  import { WebglGlassBackdrop } from "@/lib/glass/webglGlass";
  import { beat } from "@/lib/stores/beat";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { palette } from "@/lib/stores/palette.svelte";
  import { Aurora } from "./aurora";
  import { mountCanvas } from "./mountCanvas";

  const aurora = new Aurora();
  const glassBackdrop =
    glassContext.mode === "webgl"
      ? new WebglGlassBackdrop(aurora.canvas, glassContext.distortion, glassContext.chromatic)
      : null;
  const visibleCanvas = glassBackdrop?.canvas ?? aurora.canvas;
  glassContext.backdrop = glassBackdrop;
  visibleCanvas.style.cssText = "position:fixed;inset:0;width:100%;height:100%;z-index:-1";

  $effect(() => {
    aurora.setPalette(palette);
  });

  $effect(() => {
    aurora.setActive(nowPlaying.isPlaying);
  });

  onMount(() => {
    const resize = () => aurora.resize(innerWidth, innerHeight);
    resize();
    addEventListener("resize", resize);
    aurora.start();
    glassBackdrop?.start();
    const beatTimer = setInterval(() => aurora.setBeat(beat.bass), 33);
    return () => {
      clearInterval(beatTimer);
      removeEventListener("resize", resize);
      glassBackdrop?.stop();
      glassContext.backdrop = null;
      aurora.destroy();
    };
  });
</script>

<div class="backdrop" use:mountCanvas={visibleCanvas}></div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: -1;
    pointer-events: none;
  }
</style>
