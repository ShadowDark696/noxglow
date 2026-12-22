<script lang="ts">
  import type { TvCastStatus, TvDevice } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { tvCast, tvScan, tvStop } from "@/lib/ipc/client";

  const CAST_KEY = "noxglow-tv-host";

  const statusText: Record<TvCastStatus, Parameters<typeof t>[0]> = {
    playing: "tvPlaying",
    "needs-approval": "tvNeedsApproval",
    "no-adb": "tvNoAdb",
    unreachable: "tvUnreachable",
    failed: "tvFailed",
  };

  let devices = $state<TvDevice[] | null>(null);
  let isScanning = $state(false);
  let busyHost = $state<string | null>(null);
  let castHost = $state<string | null>(localStorage.getItem(CAST_KEY));
  let notes = $state<Record<string, TvCastStatus>>({});

  async function scan(): Promise<void> {
    isScanning = true;
    devices = await tvScan().catch(() => []);
    isScanning = false;
  }

  function remember(host: string | null): void {
    castHost = host;
    if (host) localStorage.setItem(CAST_KEY, host);
    else localStorage.removeItem(CAST_KEY);
  }

  async function cast(host: string): Promise<void> {
    busyHost = host;
    const status = await tvCast(host).catch((): TvCastStatus => "failed");
    notes = { ...notes, [host]: status };
    if (status === "playing") remember(host);
    busyHost = null;
  }

  async function stop(host: string): Promise<void> {
    busyHost = host;
    await tvStop(host).catch(() => undefined);
    notes = Object.fromEntries(Object.entries(notes).filter(([key]) => key !== host));
    remember(null);
    busyHost = null;
  }

  onMount(scan);
</script>

<h3 class="set-head">{t("tv")}</h3>
<div class="set-block">
  <p class="set-note">{t("tvHint")}</p>
  {#if devices && devices.length === 0 && !isScanning}
    <p class="set-note">{t("tvNone")}</p>
  {/if}
  {#each devices ?? [] as device (device.host)}
    <div class="device">
      <div class="name">
        <strong>{device.name}</strong>
        <span>{device.host}</span>
      </div>
      {#if castHost === device.host}
        <button
          type="button"
          class="set-button"
          disabled={busyHost !== null}
          onclick={() => stop(device.host)}
        >
          {t("tvStop")}
        </button>
      {:else}
        <button
          type="button"
          class="set-button strong"
          disabled={!device.hasDebugging || busyHost !== null}
          onclick={() => cast(device.host)}
        >
          {busyHost === device.host ? t("tvConnecting") : t("tvCast")}
        </button>
      {/if}
    </div>
    {#if !device.hasDebugging}
      <p class="set-note">{t("tvNoDebugging")}</p>
    {:else if notes[device.host]}
      <p class="set-note" class:good={notes[device.host] === "playing"}>
        {t(statusText[notes[device.host] ?? "failed"])}
      </p>
    {/if}
  {/each}
  <button type="button" class="set-button" disabled={isScanning} onclick={scan}>
    {isScanning ? t("tvSearching") : t("tvSearch")}
  </button>
</div>

<style>
  .device {
    display: flex;
    gap: 12px;
    align-items: center;
    justify-content: space-between;
    width: 100%;
    min-width: 0;
  }

  .name {
    display: grid;
    min-width: 0;
  }

  .name strong {
    overflow: hidden;
    font-size: 13px;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name span {
    font-size: 11px;
    color: var(--ink-soft);
  }
</style>
