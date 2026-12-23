<script lang="ts">
  import type { UpdateInfo } from "@shared/contract";
  import { t } from "@/lib/i18n/index.svelte";
  import { checkUpdates, installUpdate } from "@/lib/ipc/client";
  import { patchSettings, settingsState } from "@/lib/stores/settings.svelte";
  import SwitchBlock from "./SwitchBlock.svelte";

  const updatesItself = !navigator.userAgent.includes("Mac");

  let info = $state<UpdateInfo | null>(null);
  let isBusy = $state(false);
  let isUnreachable = $state(false);

  async function check(): Promise<void> {
    isBusy = true;
    isUnreachable = false;
    info = await checkUpdates().catch(() => {
      isUnreachable = true;
      return null;
    });
    isBusy = false;
  }

  let isInstalling = $state(false);
  let hasFailed = $state(false);

  async function install(): Promise<void> {
    isInstalling = true;
    hasFailed = false;
    hasFailed = !(await installUpdate().catch(() => false));
    isInstalling = false;
  }
</script>

{#if updatesItself}
  <SwitchBlock
    title={t("autoUpdate")}
    hint={t("autoUpdateHint")}
    checked={settingsState.current?.updates?.automatic ?? true}
    onchange={(automatic) => patchSettings("updates", { automatic })}
  />
{/if}
<div class="block">
  <span class="caption">{t("updates")}</span>
  <div class="line">
    <button type="button" class="action" disabled={isBusy} onclick={check}>
      {isBusy ? t("updateChecking") : t("checkUpdates")}
    </button>
    {#if isUnreachable}
      <span class="result">{t("updateUnreachable")}</span>
    {:else if info}
      <span class="result">
        {#if info.available}
          {t("updateAvailable", { version: info.latest, current: info.current })}
        {:else}
          {t("updateLatest", { version: info.current })}
        {/if}
      </span>
    {/if}
  </div>
  {#if info?.available}
    <div class="line">
      <button type="button" class="action" disabled={isInstalling} onclick={install}>
        {isInstalling ? t("updateInstalling") : t("updateInstall")}
      </button>
      {#if hasFailed}
        <span class="result">{t("updateFailed")}</span>
      {/if}
    </div>
  {/if}
  {#if info?.available && info.notes}
    <p class="notes">{info.notes}</p>
  {/if}
  {#if info?.available && info.url}
    <p class="link">{info.url}</p>
  {/if}
</div>

<style>
  .block {
    display: grid;
    gap: 8px;
    padding: 14px 16px;
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.05);
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
  }

  .action {
    padding: 8px 14px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.06);
    color: inherit;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    transition: background 220ms var(--ease-out);
  }

  .action:hover {
    background: rgba(255, 255, 255, 0.14);
  }

  .action:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .result {
    font-size: 12px;
    color: rgba(255, 255, 255, 0.7);
  }

  .notes {
    max-height: 88px;
    margin: 0;
    overflow-y: auto;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.66);
    white-space: pre-line;
  }

  .link {
    margin: 0;
    font-size: 11px;
    color: oklch(from var(--np-accent) 0.85 max(c, 0.12) h);
    word-break: break-all;
    user-select: all;
  }
</style>
