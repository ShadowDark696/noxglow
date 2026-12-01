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

<div class="block">
  <span class="caption">{t("tv")}</span>
  <p class="hint">{t("tvHint")}</p>
  {#if devices && devices.length === 0 && !isScanning}
    <p class="hint">{t("tvNone")}</p>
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
          class="primary stop"
          disabled={busyHost !== null}
          onclick={() => stop(device.host)}
        >
          {t("tvStop")}
        </button>
      {:else}
        <button
          type="button"
          class="primary"
          disabled={!device.hasDebugging || busyHost !== null}
          onclick={() => cast(device.host)}
        >
          {busyHost === device.host ? t("tvConnecting") : t("tvCast")}
        </button>
      {/if}
    </div>
    {#if !device.hasDebugging}
      <p class="note">{t("tvNoDebugging")}</p>
    {:else if notes[device.host]}
      <p class="note" class:good={notes[device.host] === "playing"}>
        {t(statusText[notes[device.host] ?? "failed"])}
      </p>
    {/if}
  {/each}
  <button type="button" class="ghost" disabled={isScanning} onclick={scan}>
    {isScanning ? t("tvSearching") : t("tvSearch")}
  </button>
</div>

<style>
  .block {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    justify-items: start;
    padding: 14px 16px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .hint,
  .note {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.62);
  }

  .note {
    margin-top: -4px;
    font-size: 11px;
    color: rgba(255, 255, 255, 0.5);
  }

  .note.good {
    color: oklch(from var(--np-accent) 0.82 max(c, 0.12) h);
  }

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
    color: rgba(255, 255, 255, 0.48);
  }

  button {
    border: 0;
    font: inherit;
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .primary {
    flex: none;
    height: 32px;
    padding: 0 18px;
    border-radius: 999px;
    background: #fff;
    color: #111116;
    font-size: 12px;
    font-weight: 700;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.25);
    transition:
      transform 360ms cubic-bezier(0.34, 1.6, 0.5, 1),
      background 220ms var(--ease-out),
      color 220ms var(--ease-out);
  }

  .primary:not(:disabled):hover {
    transform: translateY(-1px) scale(1.03);
  }

  .primary:not(:disabled):active {
    transform: scale(0.96);
  }

  .primary.stop {
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.14);
    color: rgba(255, 255, 255, 0.82);
  }

  .primary.stop:not(:disabled):hover {
    background: rgba(255, 90, 100, 0.16);
    box-shadow: inset 0 0 0 1px rgba(255, 120, 130, 0.4);
    color: #ffb3b9;
  }

  .ghost {
    height: 30px;
    padding: 0 16px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.12);
    color: rgba(255, 255, 255, 0.82);
    font-size: 12px;
    font-weight: 600;
  }

  .ghost:not(:disabled):hover {
    background: rgba(255, 255, 255, 0.14);
  }
</style>
