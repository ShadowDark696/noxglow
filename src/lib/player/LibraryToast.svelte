<script lang="ts">
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { listen } from "@/lib/ipc/client";
  import { recording } from "@/lib/lyrics/recorder.svelte";
  import { popIn, popOut } from "@/lib/ui/motion";

  const SHOW_MS = 4200;

  let added = $state(0);
  let removed = $state(0);
  let visible = $state(false);
  let ffmpegNote = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let noteTimer: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    if (recording.missingFfmpeg === 0) return;
    ffmpegNote = true;
    clearTimeout(noteTimer);
    noteTimer = setTimeout(() => (ffmpegNote = false), SHOW_MS * 2);
  });

  onMount(() => {
    const stop = listen("library-changed", (change) => {
      const plus = change.added?.length ?? 0;
      const minus = change.removed?.length ?? 0;
      if (plus === 0 && minus === 0) return;
      added = plus;
      removed = minus;
      visible = true;
      clearTimeout(timer);
      timer = setTimeout(() => (visible = false), SHOW_MS);
    });
    return () => {
      clearTimeout(timer);
      clearTimeout(noteTimer);
      stop.then((unlisten) => unlisten());
    };
  });
</script>

<div class="dock">
  {#if visible}
    <div class="toast" role="status" use:glass={{ radius: 999, variant: "menu" }} in:popIn out:popOut>
      <span>{t("libraryUpdated")}</span>
      {#if added > 0}<b class="plus">+{added}</b>{/if}
      {#if removed > 0}<b class="minus">−{removed}</b>{/if}
    </div>
  {/if}
  {#if ffmpegNote}
    <div class="toast" role="alert" use:glass={{ radius: 999, variant: "menu" }} in:popIn out:popOut>
      <span>{t("recordNeedsFfmpeg")}</span>
    </div>
  {/if}
</div>

<style>
  .dock {
    position: fixed;
    right: 0;
    bottom: 28px;
    left: 0;
    z-index: 70;
    display: grid;
    gap: 8px;
    justify-items: center;
    pointer-events: none;
  }

  .toast {
    display: flex;
    gap: 10px;
    align-items: center;
    padding: 9px 18px;
    color: #fff;
    font-size: 13px;
  }

  .plus {
    color: rgb(150, 255, 190);
  }

  .minus {
    color: rgb(255, 160, 160);
  }
</style>
