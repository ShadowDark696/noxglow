<script lang="ts">
  import { onMount } from "svelte";
  import { wallpaperCacheClear, wallpaperCacheSize } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";

  interface Props {
    label: string;
    hint?: string;
  }

  let { label, hint }: Props = $props();

  let bytes = $state<number | null>(null);
  let isBusy = $state(false);

  const shown = $derived(bytes === null ? "..." : `${Math.round(bytes / 1_000_000)} MB`);

  async function refresh(): Promise<void> {
    bytes = await wallpaperCacheSize().catch(() => null);
  }

  async function clear(): Promise<void> {
    if (isBusy) return;
    isBusy = true;
    await wallpaperCacheClear().catch(() => undefined);
    await refresh();
    isBusy = false;
  }

  onMount(() => {
    refresh();
  });
</script>

<div class="cache">
  <span class="title">
    {label}
    {#if hint}<small>{hint}</small>{/if}
  </span>
  <span class="size">{shown}</span>
  <button class="clear" disabled={isBusy || !bytes} onclick={clear}>{t("clearCache")}</button>
</div>

<style>
  .cache {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    min-height: 56px;
    padding: 10px 14px 10px 18px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .title {
    display: grid;
    flex: 1;
    gap: 2px;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .title small {
    font-size: 12px;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.5);
  }

  .size {
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    color: rgba(255, 255, 255, 0.7);
  }

  .clear {
    padding: 7px 14px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
    font: inherit;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
    transition: background 200ms var(--ease-out);
  }

  .clear:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.18);
  }

  .clear:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
