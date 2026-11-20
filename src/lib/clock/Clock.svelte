<script lang="ts">
  import { onMount } from "svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";

  let now = $state(new Date());

  const is24h = $derived(settingsState.current?.clock.format24h ?? true);
  const time = $derived(
    now
      .toLocaleTimeString([], { hour: "numeric", minute: "2-digit", hour12: !is24h })
      .replace(/\s?[AP]M$/i, ""),
  );
  const date = $derived(
    now.toLocaleDateString("en-US", { weekday: "short", month: "short", day: "numeric" }).replace(",", ""),
  );

  onMount(() => {
    const timer = setInterval(() => {
      now = new Date();
    }, 1000);
    return () => clearInterval(timer);
  });
</script>

<div class="clock">
  <span class="date">{date}</span>
  <span class="time">{time}</span>
</div>

<style>
  .clock {
    display: grid;
    justify-items: center;
    user-select: none;
  }

  .date {
    font-size: calc(15 * var(--u, 1px));
    font-weight: 500;
    color: rgba(255, 255, 255, 0.85);
    text-shadow: 0 1px 8px rgba(0, 0, 0, 0.45);
  }

  .time {
    height: calc(160 * var(--u, 1px));
    font-family: "Oswald", var(--font-clock);
    font-size: calc(160 * var(--u, 1px));
    font-weight: 200;
    line-height: 1;
    background: linear-gradient(
      180deg,
      color-mix(in srgb, var(--np-accent) 92%, transparent) 0%,
      color-mix(in srgb, var(--np-accent) 55%, transparent) 100%
    );
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    filter: drop-shadow(0 4px 24px rgba(0, 0, 0, 0.35));
    transform: scale(0.72, 1.7);
    transform-origin: top center;
    font-variant-numeric: tabular-nums;
  }
</style>
