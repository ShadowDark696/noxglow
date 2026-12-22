<script lang="ts">
  import type { UpdateInfo } from "@shared/contract";
  import { t } from "@/lib/i18n/index.svelte";
  import { checkUpdates, installUpdate, openWeb } from "@/lib/ipc/client";

  let info = $state<UpdateInfo | null>(null);
  let isBusy = $state(false);
  let isInstalling = $state(false);
  let hasFailed = $state(false);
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

  async function install(): Promise<void> {
    isInstalling = true;
    hasFailed = false;
    hasFailed = !(await installUpdate().catch(() => false));
    isInstalling = false;
  }
</script>

<div class="set-row">
  <span class="set-title">
    {t("updates")}
    <small>
      {#if isUnreachable}
        {t("updateUnreachable")}
      {:else if !info}
        {t("updatesHint")}
      {:else if info.available}
        {t("updateAvailable", { version: info.latest, current: info.current })}
      {:else}
        {t("updateLatest", { version: info.current })}
      {/if}
    </small>
  </span>
  {#if info?.available}
    <button type="button" class="set-button strong" disabled={isInstalling} onclick={install}>
      {isInstalling ? t("updateInstalling") : t("updateInstall")}
    </button>
  {:else}
    <button type="button" class="set-button" disabled={isBusy} onclick={check}>
      {isBusy ? t("updateChecking") : t("checkUpdates")}
    </button>
  {/if}
</div>
{#if info?.available}
  {#if hasFailed}
    <p class="set-note bad">{t("updateFailed")}</p>
  {/if}
  {#if info.notes}
    <p class="set-note notes">{info.notes}</p>
  {/if}
  {#if info.url}
    <button type="button" class="set-button" onclick={() => openWeb(info?.url ?? "")}>
      {t("updateWhatsNew")}
    </button>
  {/if}
{/if}

<style>
  .notes {
    max-height: 96px;
    margin-bottom: 10px;
    overflow-y: auto;
    white-space: pre-line;
  }
</style>
