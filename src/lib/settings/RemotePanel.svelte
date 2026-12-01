<script lang="ts">
  import type { RemoteInfo } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { remoteInfo } from "@/lib/ipc/client";
  import PartyPanel from "./PartyPanel.svelte";
  import TvPanel from "./TvPanel.svelte";

  let info = $state<RemoteInfo | null>(null);

  onMount(async () => {
    info = await remoteInfo().catch(() => null);
  });
</script>

{#if info}
  <div class="block">
    <div class="head">
      <span class="caption">{t("remote")}</span>
      <span class="state" class:on={info.online}>
        {info.online ? t("remoteOnline") : t("remoteOffline")}
      </span>
    </div>
    <p class="hint">{t("remoteHint")}</p>
    <img class="qr" src={info.qr} alt={t("remoteScan")} />
    <p class="url">{info.url}</p>
    <p class="warning">{t("remoteWarning")}</p>
  </div>
{/if}
<TvPanel />
<PartyPanel />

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

  .head {
    display: flex;
    gap: 10px;
    align-items: center;
    justify-content: space-between;
    width: 100%;
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .state {
    padding: 2px 9px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    font-size: 11px;
    font-weight: 600;
  }

  .state.on {
    background: oklch(from var(--np-accent) 0.7 max(c, 0.14) h / 0.5);
    color: #fff;
  }

  .hint {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.62);
  }

  .qr {
    width: 148px;
    height: 148px;
    padding: 8px;
    border-radius: 14px;
    background: #fff;
    image-rendering: pixelated;
  }

  .url {
    max-width: 100%;
    margin: 0;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.78);
    word-break: break-all;
    user-select: all;
  }

  .warning {
    margin: 0;
    font-size: 11px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.48);
  }
</style>
