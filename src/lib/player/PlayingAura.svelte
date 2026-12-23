<script lang="ts">
  import { laterFrame, takeFrame } from "@/lib/perf/frameCap";
  import { paceMs } from "@/lib/perf/pace";
  import { onKick } from "@/lib/stores/beat";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { palette } from "@/lib/stores/palette.svelte";

  const SPARKS = 26;
  const FLARE_MS = 1000 / 30;
  const FADE_PER_MS = Math.log(0.9) / (1000 / 60);

  const sparks = Array.from({ length: SPARKS }, (_, index) => ({
    left: Math.random() * 100,
    top: 15 + Math.random() * 75,
    size: 5 + Math.random() * 6,
    delay: -Math.random() * 6,
    duration: 3.8 + Math.random() * 3,
    drift: (Math.random() - 0.5) * 60,
    tint: index % 3,
  }));

  let flare = $state<HTMLDivElement>();

  $effect(() => {
    if (!nowPlaying.isPlaying || !flare) return;
    const layer = flare;
    let cancel = () => {};
    let due = 0;
    let last = 0;
    let level = 0;
    let shown = 0;
    let isRunning = false;
    const tick = (now: number) => {
      const capped = takeFrame(due, now, Math.max(FLARE_MS, paceMs()));
      due = capped.due;
      if (capped.draw) {
        const faded = level * Math.exp(FADE_PER_MS * Math.min(100, now - last));
        last = now;
        level = faded < 0.01 ? 0 : faded;
        if (Math.abs(level - shown) >= 0.01 || (level === 0 && shown !== 0)) {
          shown = level;
          layer.style.opacity = level.toFixed(2);
        }
      }
      isRunning = shown > 0;
      if (isRunning) cancel = laterFrame(due - now, tick);
    };
    const stopKicks = onKick(() => {
      level = 1;
      if (isRunning) return;
      isRunning = true;
      last = performance.now();
      cancel = laterFrame(0, tick);
    });
    return () => {
      stopKicks();
      cancel();
      layer.style.opacity = "0";
    };
  });
</script>

<div
  class="aura"
  class:on={nowPlaying.isPlaying}
  style:--aura-a={palette.primary}
  style:--aura-b={palette.accent}
  aria-hidden="true"
>
  <div class="glow breath"></div>
  <div class="glow flare" bind:this={flare}></div>
  {#each sparks as spark, index (index)}
    <span
      class="spark tint-{spark.tint}"
      style:left="{spark.left}%"
      style:top="{spark.top}%"
      style:--size="{spark.size}px"
      style:--drift="{spark.drift}px"
      style:animation-delay="{spark.delay}s"
      style:animation-duration="{spark.duration}s"
      onanimationend={(event) => (event.currentTarget.style.display = "none")}
    ></span>
  {/each}
</div>

<style>
  .aura {
    position: absolute;
    top: 0;
    left: 50%;
    z-index: 0;
    width: calc(var(--card-u) * var(--u, 1px));
    height: calc(var(--card-u) * 1.27 * var(--u, 1px));
    margin-left: calc(var(--card-u) * var(--u, 1px) / -2);
    opacity: 0;
    pointer-events: none;
    transition: opacity 800ms ease-in-out;
  }

  .aura.on {
    opacity: 1;
  }

  .glow {
    position: absolute;
    inset: 10px;
    border-radius: calc(20 * var(--u, 1px));
    background: var(--aura-a);
    box-shadow: 0 0 64px 26px var(--aura-a);
    filter: blur(14px);
  }

  .breath {
    animation: breath 4.6s ease-in-out infinite;
  }

  .flare {
    opacity: 0;
    transform: scale(1.06);
    will-change: opacity;
  }

  .aura:not(.on) .breath,
  .aura:not(.on) .spark {
    animation-play-state: paused;
  }

  .spark {
    position: absolute;
    width: var(--size);
    height: var(--size);
    margin: calc(var(--size) / -2) 0 0 calc(var(--size) / -2);
    border-radius: 50%;
    opacity: 0;
    animation: rise linear infinite;
  }

  .tint-0 {
    background: radial-gradient(circle, #fff 0%, var(--aura-a) 30%, transparent 70%);
  }

  .tint-1 {
    background: radial-gradient(circle, #fff 0%, var(--aura-b) 30%, transparent 70%);
  }

  .tint-2 {
    background: radial-gradient(
      circle,
      #fff 0%,
      color-mix(in oklab, var(--aura-a), #fff 45%) 30%,
      transparent 70%
    );
  }

  @keyframes breath {
    0%,
    100% {
      opacity: 0.6;
      transform: scale(0.97);
    }

    50% {
      opacity: 1;
      transform: scale(1.03);
    }
  }

  @keyframes rise {
    0% {
      opacity: 0;
      transform: translate(0, 0) scale(0.6);
    }

    15% {
      opacity: 0.9;
    }

    100% {
      opacity: 0;
      transform: translate(var(--drift), -140px) scale(1.1);
    }
  }
</style>
