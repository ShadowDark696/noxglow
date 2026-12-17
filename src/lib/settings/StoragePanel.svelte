<script lang="ts">
  import type { StorageUsage } from "@shared/contract";
  import { onMount } from "svelte";
  import { storageUsage } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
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
  const total = $derived(usage ? formatBytes(totalBytes(usage)) : "...");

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

<div class="storage">
  <div class="head">
    <span class="title">
      {t("storage")}
      <small>{t("storageHint")}</small>
    </span>
    <button class="refresh" disabled={isBusy} onclick={refresh}>{t("refresh")}</button>
  </div>
  <div class="rows">
    {#each rows as row (row.key)}
      <div class="row">
        <span>{row.label}</span>
        <span class="size">{usage ? formatBytes(row.bytes) : "..."}</span>
      </div>
    {/each}
    <div class="row total">
      <span>{t("storageTotal")}</span>
      <span class="size">{total}</span>
    </div>
  </div>
</div>

<style>
  .storage {
    display: grid;
    gap: 10px;
    padding: 14px 14px 16px 18px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .head {
    display: flex;
    align-items: flex-start;
    gap: var(--space-4);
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
    line-height: 1.35;
    color: rgba(255, 255, 255, 0.5);
  }

  .refresh {
    flex: none;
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

  .refresh:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.18);
  }

  .refresh:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .rows {
    display: grid;
    gap: 5px;
    padding-top: 9px;
    border-top: 1px solid rgba(255, 255, 255, 0.07);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.65);
  }

  .row.total {
    margin-top: 3px;
    padding-top: 7px;
    border-top: 1px solid rgba(255, 255, 255, 0.07);
    font-weight: 600;
    color: rgba(255, 255, 255, 0.9);
  }

  .size {
    font-variant-numeric: tabular-nums;
  }
</style>
