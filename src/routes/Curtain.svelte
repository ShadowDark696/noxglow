<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { onMount } from "svelte";
  import Wallpaper from "@/routes/Wallpaper.svelte";
  import { toggleCurtain } from "@/lib/ipc/client";

  let isShown = $state(false);

  onMount(() => {
    requestAnimationFrame(() => (isShown = true));
  });

  function close(): void {
    isShown = false;
    setTimeout(() => void toggleCurtain(), 700);
  }
</script>

<button type="button" class="curtain" class:shown={isShown} aria-label={t("close")} onclick={close}>
  <Wallpaper />
</button>

<style>
  .curtain {
    position: fixed;
    inset: 0;
    padding: 0;
    border: 0;
    background: #000;
    opacity: 0;
    cursor: default;
    transition: opacity 700ms ease-in-out;
  }

  .curtain.shown {
    opacity: 1;
  }
</style>
