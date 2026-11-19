<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import { sleepTimer } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { closePanel } from "@/lib/stores/ui.svelte";

  const options: (number | null)[] = [null, 15, 30, 45, 60, 90];

  function choose(minutes: number | null): void {
    sleepTimer(minutes);
    closePanel();
  }
</script>

<div class="menu" use:glass={{ radius: 20, variant: "menu" }} role="menu">
  {#each options as minutes (minutes)}
    <button role="menuitem" onclick={() => choose(minutes)}>
      {minutes === null ? t("off") : t("minutes", { n: minutes })}
    </button>
  {/each}
</div>

<style>
  .menu {
    display: grid;
    gap: 2px;
    min-width: 160px;
    padding: var(--space-2);
  }

  button {
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--np-light);
    font: inherit;
    cursor: pointer;
    text-align: left;
  }

  button:hover {
    background: rgba(255, 255, 255, 0.12);
  }
</style>
