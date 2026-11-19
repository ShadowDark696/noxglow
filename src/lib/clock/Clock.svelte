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
    font-size: calc(13 * var(--u, 1px));
    font-weight: 600;
    color: var(--np-accent);
  }

  .time {
    height: calc(160 * var(--u, 1px));
    font-family: "Oswald", var(--font-clock);
    font-size: calc(160 * var(--u, 1px));
    font-weight: 200;
    line-height: 1;
    color: var(--np-primary);
    transform: scale(0.72, 1.7);
    transform-origin: top center;
    font-variant-numeric: tabular-nums;
    opacity: 0.92;
  }
</style>
