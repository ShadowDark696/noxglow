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
  <div class="phone">
    <img src={info.qr} alt={t("remoteScan")} />
    <div>
      <p class="lead">{t("remoteScan")}</p>
      <span class="set-state" class:on={info.online}>
        {info.online ? t("remoteOnline") : t("remoteOffline")}
      </span>
      <p class="url">{info.url}</p>
      <p class="set-note">{t("remoteWarning")}</p>
    </div>
  </div>
{/if}
<PartyPanel />
<TvPanel />

<style>
  .phone {
    display: flex;
    align-items: center;
    gap: 26px;
    padding: 10px 0 6px;
  }

  .phone > div {
    display: grid;
    gap: 8px;
    min-width: 0;
  }

  img {
    flex: none;
    width: 152px;
    height: 152px;
    padding: 9px;
    border-radius: 6px;
    background: #fff;
    image-rendering: pixelated;
  }

  p {
    margin: 0;
  }

  .lead {
    font-family: var(--serif);
    font-size: 20px;
    line-height: 1.25;
  }

  .url {
    color: var(--moon-lit);
    font-size: 13px;
    word-break: break-all;
    user-select: all;
  }
</style>
