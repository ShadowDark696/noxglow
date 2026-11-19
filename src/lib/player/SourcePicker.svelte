<script lang="ts">
  import type { SourceId } from "@shared/contract";
  import { setSource } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { closePanel } from "@/lib/stores/ui.svelte";
  import Icon from "@/lib/ui/Icon.svelte";

  const sources: { id: SourceId; label: string }[] = [
    { id: "auto", label: "" },
    { id: "apple", label: "Apple Music" },
    { id: "spotify", label: "Spotify" },
    { id: "ytmusic", label: "YouTube Music" },
    { id: "soundcloud", label: "SoundCloud" },
    { id: "amazon", label: "Amazon Music" },
    { id: "local", label: "Local files" },
  ];

  const current = $derived(settingsState.current?.source ?? "auto");

  function choose(id: SourceId): void {
    setSource(id);
    closePanel();
  }
</script>

<div class="menu" use:glass={{ radius: 20, variant: "menu" }} role="menu">
  {#each sources as source (source.id)}
    <button role="menuitem" onclick={() => choose(source.id)}>
      <span>{source.label || t("automatic")}</span>
      {#if current === source.id}<Icon name="check" size={16} />{/if}
    </button>
  {/each}
</div>

<style>
  .menu {
    display: grid;
    gap: 2px;
    min-width: 220px;
    padding: var(--space-2);
  }

  button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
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
