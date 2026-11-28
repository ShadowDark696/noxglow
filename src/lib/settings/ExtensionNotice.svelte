<script lang="ts">
  import type { BridgeBrowser, BridgeSetup, ExtensionSetup } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { bridgeSetup, extensionState, openExtensionFolder } from "@/lib/ipc/client";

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

<div class="block">
  <div class="head">
    <span class="caption">{t("browserExtension")}</span>
    {#if setup}
      <span class="state" class:on={setup.connected}>
        {setup.connected ? t("extensionConnected") : t("extensionDisconnected")}
      </span>
    {/if}
  </div>
  {#if setup?.connected}
    {#if setup.version}<p class="version">v{setup.version}</p>{/if}
  {:else}
    <p class="hint">{t("bridgeWhy")}</p>
    <div class="chips" role="radiogroup" aria-label={t("bridgeBrowser")}>
      {#each BROWSERS as item (item.id)}
        <button
          type="button"
          class="chip"
          class:on={browser === item.id}
          role="radio"
          aria-checked={browser === item.id}
          onclick={() => (browser = item.id)}
        >
          {item.name}
        </button>
      {/each}
    </div>
    <button type="button" class="action primary" onclick={() => void connect()}>{t("bridgeConnect")}</button>
    {#if failed}
      <p class="hint warn">{t("bridgeFailed")}</p>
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
        <button type="button" class="action" onclick={() => void copyPath()}>
          {copied ? t("bridgeCopied") : t("bridgeCopy")}
        </button>
      </div>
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

  .action.primary {
    border-color: transparent;
    background: oklch(from var(--np-accent) 0.62 max(c, 0.14) h / 0.55);
    color: #fff;
  }

  .chips {
    display: flex;
    gap: 6px;
  }

  .chip {
    padding: 6px 12px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 999px;
    background: transparent;
    color: rgba(255, 255, 255, 0.7);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .chip.on {
    background: rgba(255, 255, 255, 0.16);
    color: #fff;
  }

  .steps {
    display: grid;
    gap: 6px;
    margin: 0;
    padding-left: 20px;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.78);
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
    border-radius: 10px;
    background: rgba(0, 0, 0, 0.3);
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .warn {
    color: rgb(255, 170, 160);
  }
</style>
