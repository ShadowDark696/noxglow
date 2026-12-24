<script lang="ts">
  import { onMount } from "svelte";
  import { locale } from "@/lib/i18n/index.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { viewport } from "@/lib/stores/viewport.svelte";
  import ClockDigits from "./ClockDigits.svelte";

  const DIGITS_TALL = 229;
  const DATE_TALL = 21;

  interface Props {
    room?: number;
  }

  let { room = Infinity }: Props = $props();
  let now = $state(new Date());

  const clock = $derived(settingsState.current?.clock);
  const is24h = $derived(clock?.format24h ?? true);
  const wanted = $derived((60 + 150 * (clock?.size ?? 0.5)) / 135);
  const stretch = $derived((100 + 400 * (clock?.stretch ?? 0.55)) / 320);
  const tall = $derived(DIGITS_TALL * stretch + ((clock?.showDate ?? true) ? DATE_TALL : 0));
  const scale = $derived(Math.max(0.3, Math.min(wanted, room / tall)));
  const weight = $derived((250 + 600 * (clock?.weight ?? 0.3)) / 430);
  const tint = $derived(Math.min(40 + 100 * (clock?.tint ?? 0.45), 100));
  const isTinted = $derived((clock?.useArtworkColor ?? true) && nowPlaying.isPlaying);
  const time = $derived(
    now
      .toLocaleTimeString([], { hour: "numeric", minute: "2-digit", hour12: !is24h })
      .replace(/\s?[AP]M$/i, "")
      .replace(/^0(?=\d)/, ""),
  );
  const date = $derived(
    now
      .toLocaleDateString(locale.current === "es" ? "es" : "en-US", {
        weekday: "short",
        month: "short",
        day: "numeric",
      })
      .replace(",", ""),
  );

  onMount(() => {
    const timer = setInterval(() => {
      now = new Date();
    }, 1000);
    return () => clearInterval(timer);
  });
</script>

<div
  class="clock"
  style:--u={`${viewport.unit * scale}px`}
  style:--clock-color={isTinted ? "var(--np-accent)" : "#f4f3f8"}
  style:--stretch={stretch}
  style:--ink-mix={`${tint}%`}
  style:--rim-mix={`${tint * 0.53}%`}
  style:--ink-width={3 * weight}
  style:--rim-width={3 * weight + 1.1}
>
  {#if clock?.showDate ?? true}
    <span class="date">{date}</span>
  {/if}
  <span class="time"><ClockDigits text={time} {stretch} {weight} /></span>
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
    color: var(--clock-color);
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.4);
  }

  .time {
    height: calc(229 * var(--stretch, 1) * var(--u, 1px));
    filter: drop-shadow(0 calc(6 * var(--u, 1px)) calc(18 * var(--u, 1px)) rgba(0, 0, 0, 0.35));
  }
</style>
