<script lang="ts">
  import { onMount } from "svelte";
  import { startNebula, type Nebula } from "./nebula";

  interface Props {
    pointerX: number;
    pointerY: number;
    energy: number;
  }

  let { pointerX, pointerY, energy }: Props = $props();
  let canvas: HTMLCanvasElement;
  let nebula = $state<Nebula | null>(null);

  onMount(() => {
    nebula = startNebula(canvas);
    nebula?.setFocus(0.24, 0.5);
    return () => nebula?.destroy();
  });

  $effect(() => {
    nebula?.setPointer(pointerX, pointerY);
  });

  $effect(() => {
    nebula?.setEnergy(energy);
  });
</script>

<div class="nebula" class:live={nebula !== null} aria-hidden="true">
  <div class="fallback" style="transform:translate3d({pointerX * -12}px,{pointerY * -8}px,0)">
    <span class="blob ember"></span>
    <span class="blob rose"></span>
    <span class="blob tide"></span>
    <span class="blob violet"></span>
  </div>
  <canvas bind:this={canvas}></canvas>
</div>

<style>
  .nebula {
    position: absolute;
    inset: 0;
    overflow: hidden;
    background: radial-gradient(90% 90% at 25% 50%, #0f1c5c 0%, #081038 45%, #040716 100%);
    animation: dawn 1.4s ease-out backwards;
  }

  .live .fallback {
    display: none;
  }

  .fallback {
    position: absolute;
    inset: -40px;
    transition: transform 0.6s cubic-bezier(0.2, 0.8, 0.3, 1);
  }

  .blob {
    position: absolute;
    border-radius: 50%;
    will-change: transform;
  }

  .ember {
    width: 560px;
    height: 560px;
    left: -120px;
    top: 120px;
    background: radial-gradient(circle, rgba(255, 128, 60, 0.35) 0%, rgba(255, 96, 32, 0) 65%);
    animation: drift-a 18s ease-in-out infinite alternate;
  }

  .rose {
    width: 480px;
    height: 480px;
    left: 220px;
    top: 260px;
    background: radial-gradient(circle, rgba(200, 60, 120, 0.3) 0%, rgba(236, 52, 140, 0) 65%);
    animation: drift-b 22s ease-in-out infinite alternate;
  }

  .tide {
    width: 680px;
    height: 680px;
    right: -200px;
    top: -280px;
    background: radial-gradient(circle, rgba(60, 100, 255, 0.5) 0%, rgba(60, 100, 255, 0) 65%);
    animation: drift-c 26s ease-in-out infinite alternate;
  }

  .violet {
    width: 460px;
    height: 460px;
    right: 20px;
    bottom: -200px;
    background: radial-gradient(circle, rgba(90, 80, 255, 0.35) 0%, rgba(150, 80, 255, 0) 65%);
    animation: drift-a 20s ease-in-out infinite alternate-reverse;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
  }

  @keyframes dawn {
    from {
      opacity: 0;
    }
  }

  @keyframes drift-a {
    to {
      transform: translate3d(90px, -60px, 0) scale(1.15);
    }
  }

  @keyframes drift-b {
    to {
      transform: translate3d(-120px, -40px, 0) scale(0.9);
    }
  }

  @keyframes drift-c {
    to {
      transform: translate3d(-80px, 90px, 0) scale(1.1);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .blob {
      animation: none;
    }
  }
</style>
