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

<h3 class="set-head">{t("localMusic")}</h3>
<div class="set-block">
  <p class="set-note">{t("localMusicHint")}</p>
  <div class="set-line">
    <button type="button" class="set-button" disabled={isBusy} onclick={add}>
      {isBusy ? t("working") : t("addFolder")}
    </button>
    {#if count !== null}
      <span class="set-note">{count > 0 ? t("folderAdded", { n: count }) : t("folderEmpty")}</span>
    {/if}
  </div>
</div>
