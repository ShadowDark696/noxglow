<script lang="ts">
  import type { BridgeBrowser, BridgeSetup } from "@shared/contract";
  import { locale, t } from "@/lib/i18n/index.svelte";
  import { openExtensionFolder } from "@/lib/ipc/client";
  import { GUIDE_STEPS, shotFor } from "@/lib/settings/extensionShots";

  interface Props {
    browser: BridgeBrowser;
    name: string;
    page: string;
    guide: BridgeSetup;
    isPageCopied: boolean;
  }

  const { browser, name, page, guide, isPageCopied }: Props = $props();

  const isWindows = navigator.userAgent.includes("Windows");
  const isMac = navigator.userAgent.includes("Mac");
  const paste = isMac ? "Cmd+V" : "Ctrl+V";
  const find = isMac ? "Cmd+Shift+G" : "Ctrl+L";

  let index = $state(0);
  let copied = $derived(isPageCopied);

  const step = $derived(GUIDE_STEPS[index] ?? "page");
  const isLast = $derived(index === GUIDE_STEPS.length - 1);
  const value = $derived(step === "page" ? page : guide.path);
  const shot = $derived(step === "folder" && !isWindows ? null : shotFor(browser, step, locale.current));
  const text = $derived.by(() => {
    if (step === "page") return t(guide.opened ? "bridgeStepOpened" : "bridgeStepOpen", { name, paste });
    if (step === "dev") return t(browser === "edge" ? "bridgeStepDevEdge" : "bridgeStepDev");
    if (step === "load") return t(browser === "edge" ? "bridgeStepLoadEdge" : "bridgeStepLoad");
    return t(isWindows ? "bridgeStepPaste" : "bridgeStepPasteOther", { paste, find });
  });

  async function copy(): Promise<void> {
    copied = await navigator.clipboard
      .writeText(value)
      .then(() => true)
      .catch(() => false);
  }

  function go(next: number): void {
    index = next;
    void copy();
  }
</script>

<div class="guide">
  <p class="count">{t("bridgeStepCount", { step: index + 1, total: GUIDE_STEPS.length })}</p>
  <p class="text">{text}</p>
  {#if shot}
    <div class="shot" style:aspect-ratio="{shot.width} / {shot.height}">
      <img src={shot.src} alt="" width={shot.width} height={shot.height} draggable="false" />
      {#each shot.marks as [left, top, width, height], order (order)}
        <span
          class="mark"
          style:left="{left}%"
          style:top="{top}%"
          style:width="{width}%"
          style:height="{height}%"
        ></span>
        {#if order === 0}
          {@const isAbove = top > 70}
          <svg
            class="arrow"
            class:above={isAbove}
            style:left="{left + width / 2}%"
            style:top="{isAbove ? top : top + height}%"
            viewBox="0 0 24 34"
            aria-hidden="true"
          >
            <path d="M12 32V4M3 13l9-10 9 10" />
          </svg>
        {/if}
      {/each}
    </div>
  {/if}
  {#if step === "page" || step === "folder"}
    {#if copied}<p class="done">{t("bridgeReady")}</p>{/if}
    <div class="path">
      <code>{value}</code>
      <button type="button" class="action" onclick={() => void copy()}>
        {copied ? t("bridgeCopied") : t("bridgeCopy")}
      </button>
    </div>
  {/if}
  {#if isLast}
    <p class="done">{t("bridgeStepDone")}</p>
  {/if}
  <div class="nav">
    {#if index > 0}
      <button type="button" class="action" onclick={() => go(index - 1)}>{t("bridgeBack")}</button>
    {/if}
    {#if isLast}
      <button type="button" class="action" onclick={() => openExtensionFolder()}>
        {t("openExtensionFolder")}
      </button>
    {:else}
      <button type="button" class="action primary" onclick={() => go(index + 1)}>{t("bridgeNext")}</button>
    {/if}
  </div>
</div>

<style>
  .guide {
    --hint: oklch(from var(--np-accent) 0.82 max(c, 0.16) h);
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    min-width: 0;
    margin-top: 4px;
  }

  .count,
  .text,
  .done {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
  }

  .count,
  .done {
    color: rgba(255, 255, 255, 0.55);
  }

  .text {
    font-size: 13px;
    color: #fff;
  }

  .shot {
    position: relative;
    overflow: hidden;
    border-radius: 12px;
  }

  .shot img {
    display: block;
    width: 100%;
    height: 100%;
  }

  .mark {
    position: absolute;
    border-radius: 8px;
    box-shadow:
      0 0 0 2px var(--hint),
      0 0 14px 1px var(--hint);
  }

  .arrow {
    position: absolute;
    width: clamp(16px, 4.4%, 28px);
    overflow: visible;
    fill: none;
    stroke: var(--hint);
    stroke-width: 4;
    stroke-linecap: round;
    stroke-linejoin: round;
    filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.8));
    transform: translate(-50%, 8px);
    animation: nudge 1100ms ease-in-out infinite alternate;
  }

  .arrow.above {
    transform: translate(-50%, calc(-100% - 8px)) rotate(180deg);
    animation-name: nudge-above;
  }

  .path,
  .nav {
    display: flex;
    gap: 8px;
    align-items: center;
  }

  .nav {
    flex-wrap: wrap;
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

  .action.primary {
    border-color: transparent;
    background: oklch(from var(--np-accent) 0.62 max(c, 0.14) h / 0.55);
    color: #fff;
  }

  @keyframes nudge {
    to {
      transform: translate(-50%, 15px);
    }
  }

  @keyframes nudge-above {
    to {
      transform: translate(-50%, calc(-100% - 15px)) rotate(180deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .arrow {
      animation: none;
    }
  }
</style>
