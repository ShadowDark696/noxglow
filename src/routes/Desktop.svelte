<script lang="ts">
  import { onMount } from "svelte";
  import { beat } from "@/lib/stores/beat";
  import { startBeat } from "@/lib/stores/beat";
  import { nowPlaying, startNowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { startPalette } from "@/lib/stores/palette.svelte";

  let level = $state(0);

  onMount(() => {
    const starts = [startNowPlaying(), startPalette(), startBeat()];
    let frame = requestAnimationFrame(function tick() {
      level = beat.bass;
      frame = requestAnimationFrame(tick);
    });
    return () => {
      cancelAnimationFrame(frame);
      starts.forEach((stop) => stop.then((unlisten) => unlisten()));
    };
  });
</script>

<main class="desktop">
  <h1>{nowPlaying.track?.title ?? "Nothing playing"}</h1>
  <p>{nowPlaying.track?.artist ?? ""}</p>
  <div class="meter" style:transform="scaleX({level})"></div>
</main>

<style>
  .desktop {
    display: grid;
    place-content: center;
    gap: var(--space-3);
    height: 100%;
    background: var(--np-dark);
    text-align: center;
  }

  .meter {
    height: 6px;
    background: var(--np-accent);
    transform-origin: left;
  }
</style>
