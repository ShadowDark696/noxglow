<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { localPickFolder } from "@/lib/ipc/client";

  let count = $state<number | null>(null);
  let isBusy = $state(false);

  async function add(): Promise<void> {
    isBusy = true;
    const tracks = await localPickFolder().catch(() => []);
    isBusy = false;
    count = tracks.length;
  }
</script>

<div class="block">
  <span class="caption">{t("localMusic")}</span>
  <p class="hint">{t("localMusicHint")}</p>
  <div class="line">
    <button type="button" class="action" disabled={isBusy} onclick={add}>
      {isBusy ? t("working") : t("addFolder")}
    </button>
    {#if count !== null}
      <span class="result">{count > 0 ? t("folderAdded", { n: count }) : t("folderEmpty")}</span>
    {/if}
  </div>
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

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .hint {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.62);
  }

  .line {
    display: flex;
    gap: 12px;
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
</style>
