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
    now.toLocaleDateString("en-US", { weekday: "short", month: "short", day: "numeric" }),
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
    font-size: clamp(13px, 1.5vh, 18px);
    font-weight: 600;
    color: var(--np-accent);
    letter-spacing: 0.02em;
  }

  .time {
    margin-top: 0.4vh;
    margin-bottom: 7vh;
    font-family: "Oswald", var(--font-clock);
    font-size: 24vh;
    font-weight: 200;
    line-height: 0.82;
    letter-spacing: 0.01em;
    color: var(--np-primary);
    transform: scaleY(1.28);
    transform-origin: top center;
    font-variant-numeric: tabular-nums;
    filter: drop-shadow(0 4px 18px rgba(0, 0, 0, 0.35));
  }
</style>
