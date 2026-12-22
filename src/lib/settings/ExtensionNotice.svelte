<script lang="ts">
  import type { BridgeBrowser, BridgeSetup, ExtensionSetup } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { bridgeSetup, extensionState, openExtensionFolder } from "@/lib/ipc/client";
  import Segmented from "@/lib/ui/Segmented.svelte";

  const BROWSERS: { id: BridgeBrowser; name: string }[] = [
    { id: "chrome", name: "Chrome" },
    { id: "edge", name: "Edge" },
    { id: "brave", name: "Brave" },
  ];
  const POLL_MS = 3000;

  let setup = $state<ExtensionSetup | null>(null);
  let browser = $state<BridgeBrowser>("chrome");
  let guide = $state<BridgeSetup | null>(null);
  let copied = $state(false);
  let failed = $state(false);

  const page = $derived(`${browser}://extensions`);

  onMount(() => {
    void refresh().then(() => {
      const found = BROWSERS.find((item) => item.name === setup?.browser);
      if (found) browser = found.id;
    });
    const timer = setInterval(() => {
      if (guide && !setup?.connected) void refresh();
    }, POLL_MS);
    return () => clearInterval(timer);
  });

  async function refresh(): Promise<void> {
    setup = await extensionState().catch(() => setup);
  }

  async function connect(): Promise<void> {
    failed = false;
    guide = await bridgeSetup(browser).catch(() => null);
    if (!guide) {
      failed = true;
      return;
    }
    await copyPath();
  }

  async function copyPath(): Promise<void> {
    if (!guide) return;
    copied = await navigator.clipboard
      .writeText(guide.path)
      .then(() => true)
      .catch(() => false);
  }
</script>

<div class="set-block notice">
  <div class="set-line apart">
    <h3 class="set-head">{t("browserExtension")}</h3>
    {#if setup}
      <span class="set-state" class:on={setup.connected}>
        {setup.connected ? t("extensionConnected") : t("extensionDisconnected")}
      </span>
    {/if}
  </div>
  {#if setup?.connected}
    {#if setup.version}<p class="set-note">v{setup.version}</p>{/if}
  {:else}
    <p class="set-note">{t("bridgeWhy")}</p>
    <Segmented
      options={BROWSERS.map((item) => ({ value: item.id, label: item.name }))}
      value={browser}
      label={t("bridgeBrowser")}
      onchange={(value) => (browser = value as BridgeBrowser)}
    />
    <button type="button" class="set-button strong" onclick={() => void connect()}>
      {t("bridgeConnect")}
    </button>
    {#if failed}
      <p class="set-note bad">{t("bridgeFailed")}</p>
    {/if}
    {#if guide}
      <ol class="steps">
        <li>{guide.opened ? t("bridgeStepOpened") : t("bridgeStepOpen", { page })}</li>
        <li>{t("bridgeStepDev")}</li>
        <li>{t("bridgeStepLoad")}</li>
        <li>{t("bridgeStepPaste")}</li>
        <li>{t("bridgeStepDone")}</li>
      </ol>
      <div class="path">
        <code>{guide.path}</code>
        <button type="button" class="set-button" onclick={() => void copyPath()}>
          {copied ? t("bridgeCopied") : t("bridgeCopy")}
        </button>
      </div>
      <button type="button" class="set-button" onclick={() => openExtensionFolder()}>
        {t("openExtensionFolder")}
      </button>
    {/if}
  {/if}
</div>

<style>
  .steps {
    display: grid;
    gap: 6px;
    margin: 0;
    padding-left: 20px;
    font-size: 13px;
    line-height: 1.5;
  }

  .path {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .path code {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    padding: 6px 10px;
    border-radius: 4px;
    background: rgba(0, 0, 0, 0.3);
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .set-head {
    margin: 0;
  }

  :global(.set-row) + .notice {
    margin-top: 18px;
    border-top: 0;
  }
</style>
