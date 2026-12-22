<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { wallpaperCacheClear, wallpaperCacheSize } from "@/lib/ipc/client";

  let bytes = $state<number | null>(null);
  let isBusy = $state(false);

  const shown = $derived(bytes === null ? "..." : `${Math.round(bytes / 1_000_000)} MB`);

  async function refresh(): Promise<void> {
    bytes = await wallpaperCacheSize().catch(() => null);
  }

  async function clear(): Promise<void> {
    if (isBusy) return;
    isBusy = true;
    await wallpaperCacheClear().catch(() => undefined);
    await refresh();
    isBusy = false;
  }

  onMount(() => {
    refresh();
  });
</script>

<span class="set-note">{shown}</span>
<button type="button" class="set-button" disabled={isBusy || !bytes} onclick={clear}>
  {t("clearCache")}
</button>
