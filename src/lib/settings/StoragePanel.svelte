<script lang="ts">
  import type { StorageUsage } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { storageUsage } from "@/lib/ipc/client";
  import { formatBytes, totalBytes } from "./storageFormat";

  let usage = $state<StorageUsage | null>(null);
  let isBusy = $state(false);

  const rows = $derived([
    { key: "database", label: t("storageDatabase"), bytes: usage?.database ?? 0 },
    { key: "artwork", label: t("storageArtwork"), bytes: usage?.artwork ?? 0 },
    { key: "lyrics", label: t("storageLyrics"), bytes: usage?.lyrics ?? 0 },
    { key: "logs", label: t("storageLogs"), bytes: usage?.logs ?? 0 },
    { key: "clips", label: t("storageClips"), bytes: usage?.clips ?? 0 },
  ]);
  const sum = $derived(usage ? totalBytes(usage) : 0);

  async function refresh(): Promise<void> {
    if (isBusy) return;
    isBusy = true;
    usage = await storageUsage().catch(() => usage);
    isBusy = false;
  }

  onMount(() => {
    void refresh();
  });
</script>

<h3 class="set-head">{t("storage")}</h3>
<div class="set-block">
  <div class="set-line apart">
    <p class="set-note">{t("storageHint", { size: usage ? formatBytes(sum) : "..." })}</p>
    <button type="button" class="set-button" disabled={isBusy} onclick={refresh}>{t("refresh")}</button>
  </div>
  <dl>
    {#each rows as row (row.key)}
      <dt>{row.label}</dt>
      <dd class="track"><i style:width="{sum ? Math.max(0.5, (row.bytes / sum) * 100) : 0}%"></i></dd>
      <dd>{usage ? formatBytes(row.bytes) : "..."}</dd>
    {/each}
  </dl>
</div>

<style>
  dl {
    display: grid;
    grid-template-columns: max-content 1fr max-content;
    gap: 9px 18px;
    align-items: center;
    margin: 0;
    color: var(--ink-soft);
    font-size: 12.5px;
  }

  dd {
    margin: 0;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  .track {
    height: 2px;
    background: var(--hairline);
  }

  i {
    display: block;
    height: 100%;
    background: var(--moon-lit);
    transition: width 620ms var(--ease-out);
  }
</style>
