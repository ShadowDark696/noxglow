<script lang="ts">
  import { onMount } from "svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import ClockDigits from "./ClockDigits.svelte";

  let now = $state(new Date());

  const is24h = $derived(settingsState.current?.clock.format24h ?? true);
  const time = $derived(
    now
      .toLocaleTimeString([], { hour: "numeric", minute: "2-digit", hour12: !is24h })
      .replace(/\s?[AP]M$/i, "")
      .replace(/^0(?=\d)/, ""),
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
  <span class="time"><ClockDigits text={time} /></span>
</div>

<style>
  .clock {
    display: grid;
    justify-items: center;
    gap: calc(4 * var(--u, 1px));
    user-select: none;
  }

  .date {
    font-size: calc(13.5 * var(--u, 1px));
    font-weight: 600;
    color: var(--np-accent);
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.4);
  }

  .time {
    height: calc(229 * var(--u, 1px));
    filter: drop-shadow(0 calc(6 * var(--u, 1px)) calc(18 * var(--u, 1px)) rgba(0, 0, 0, 0.35));
  }
</style>
