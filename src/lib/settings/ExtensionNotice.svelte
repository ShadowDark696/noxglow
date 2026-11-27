<script lang="ts">
  import type { ExtensionSetup } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { extensionState, openExtensionFolder } from "@/lib/ipc/client";

  let setup = $state<ExtensionSetup | null>(null);

  onMount(async () => {
    setup = await extensionState().catch(() => null);
  });

  const text = $derived.by(() => {
    if (!setup || setup.connected) return "";
    if (setup.browser && setup.page) {
      return t("extensionInstall", { browser: setup.browser, page: setup.page });
    }
    return t("extensionNoBrowser");
  });
</script>

<div class="block">
  <div class="head">
    <span class="caption">{t("browserExtension")}</span>
    {#if setup}
      <span class="state" class:on={setup.connected}>
        {setup.connected ? t("extensionConnected") : t("extensionDisconnected")}
      </span>
    {/if}
  </div>
  {#if setup}
    {#if text}
      <p class="hint">{text}</p>
    {/if}
    {#if setup.version}
      <p class="version">v{setup.version}</p>
    {/if}
    {#if setup.copied}
      <button type="button" class="action" onclick={() => openExtensionFolder()}>
        {t("openExtensionFolder")}
      </button>
    {/if}
  {/if}
</div>

<style>
  .block {
    display: grid;
    gap: 8px;
    padding: 14px 16px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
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

  .version {
    margin: 0;
    font-size: 11px;
    color: rgba(255, 255, 255, 0.45);
  }

  .action {
    justify-self: start;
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
</style>
