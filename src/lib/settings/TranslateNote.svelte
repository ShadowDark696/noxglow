<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { lyricsTranslateReady } from "@/lib/ipc/client";
  import { settingsState } from "@/lib/stores/settings.svelte";

  let ready = $state(true);

  const chosen = $derived(settingsState.current?.lyrics.translate ?? null);

  onMount(async () => {
    ready = await lyricsTranslateReady().catch(() => false);
  });
</script>

{#if chosen && !ready}
  <p class="note">{t("translateNeedsService")}</p>
{/if}

<style>
  .note {
    margin: 4px 0 0;
    padding: 10px 14px;
    border-radius: 14px;
    background: rgba(255, 200, 120, 0.1);
    box-shadow: inset 0 0 0 1px rgba(255, 200, 120, 0.18);
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 232, 200, 0.85);
  }
</style>
