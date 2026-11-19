<script lang="ts">
  import { onMount } from "svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";

  let now = $state(new Date());

  const is24h = $derived(settingsState.current?.clock.format24h ?? true);
  const font = $derived(settingsState.current?.clock.font ?? "Bebas Neue");
  const time = $derived(
    now
      .toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: !is24h })
      .replace(/\s?[AP]M$/i, ""),
  );
  const date = $derived(now.toLocaleDateString([], { weekday: "long", month: "long", day: "numeric" }));

  onMount(() => {
    const timer = setInterval(() => {
      now = new Date();
    }, 1000);
    return () => clearInterval(timer);
  });
</script>

<div class="clock" style:font-family="'{font}', var(--font-clock)">
  <span class="date">{date}</span>
  <span class="time">{time}</span>
</div>

<style>
  .clock {
    display: grid;
    justify-items: center;
    color: var(--np-accent);
    line-height: 0.9;
    user-select: none;
  }

  .date {
    font-size: clamp(16px, 2vw, 28px);
    letter-spacing: 0.18em;
    text-transform: uppercase;
    opacity: 0.85;
  }

  .time {
    font-size: clamp(80px, 16vh, 220px);
    letter-spacing: 0.02em;
    font-variant-numeric: tabular-nums;
  }
</style>
