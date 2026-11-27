<script lang="ts">
  import type { Conflict, ConflictChoice, SourceId } from "@shared/contract";
  import { onMount } from "svelte";
  import Glass from "@/lib/glass/Glass.svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { listen, resolveConflict } from "@/lib/ipc/client";
  import { recording } from "@/lib/lyrics/recorder.svelte";
  import { sourceName } from "./sources";

  let conflict = $state<Conflict | null>(null);

  const here = $derived(conflict ? (sourceName(conflict.here as SourceId) ?? conflict.here) : "");

  onMount(() => {
    const stopping = listen("conflict", (payload) => {
      conflict = payload;
    });
    return () => {
      stopping.then((stop) => stop());
    };
  });

  async function choose(keep: ConflictChoice) {
    conflict = null;
    await resolveConflict(keep);
  }
</script>

{#if conflict && !recording.isActive}
  <div class="conflict" role="alertdialog" aria-label={t("conflictTitle")}>
    <Glass radius={22}>
      <div class="body">
        <p class="title">{t("conflictTitle")}</p>
        <p class="detail">{t("conflictDetail", { here, there: conflict.there })}</p>
        <div class="actions">
          <button type="button" class="primary" onclick={() => choose("here")}>
            {t("conflictKeep", { name: here })}
          </button>
          <button type="button" onclick={() => choose("there")}>
            {t("conflictKeep", { name: conflict.there })}
          </button>
          <button type="button" class="quiet" onclick={() => choose("both")}>{t("conflictBoth")}</button>
        </div>
      </div>
    </Glass>
  </div>
{/if}

<style>
  .conflict {
    position: absolute;
    top: calc(28 * var(--u, 1px));
    left: 50%;
    z-index: 40;
    width: min(440px, 90vw);
    transform: translateX(-50%);
    animation: drop 420ms cubic-bezier(0.34, 1.32, 0.5, 1);
  }

  .body {
    display: grid;
    gap: 10px;
    padding: 18px 20px;
    color: #fff;
  }

  .title {
    margin: 0;
    font-size: 16px;
    font-weight: 700;
  }

  .detail {
    margin: 0;
    font-size: 13px;
    opacity: 0.75;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  button {
    padding: 8px 14px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.14);
    color: inherit;
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }

  button:hover {
    background: rgba(255, 255, 255, 0.24);
  }

  .primary {
    background: #fff;
    color: #111;
  }

  .primary:hover {
    background: rgba(255, 255, 255, 0.86);
  }

  .quiet {
    background: transparent;
  }

  @keyframes drop {
    from {
      opacity: 0;
      transform: translate(-50%, -16px) scale(0.96);
    }
  }
</style>
