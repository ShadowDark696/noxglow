<script lang="ts">
  import { onMount } from "svelte";
  import { applyGlassSettings } from "@/lib/glass/glassContext";
  import Backdrop from "@/lib/gl/Backdrop.svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { setSettings } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import PlaylistsPanel from "@/lib/player/PlaylistsPanel.svelte";
  import FieldRow from "@/lib/settings/FieldRow.svelte";
  import { sections, type Field, type SectionId } from "@/lib/settings/schema";
  import { startStores } from "@/lib/stores/bootstrap";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import "@/styles/glass.css";

  let isReady = $state(false);
  let activeId = $state<SectionId>("light");

  const section = $derived(sections.find((entry) => entry.id === activeId) ?? sections[0]!);

  function readValue(field: Field): unknown {
    const group = settingsState.current?.[field.group];
    if (typeof group !== "object" || group === null) return undefined;
    return Object.entries(group).find(([name]) => name === field.key)?.[1];
  }

  function writeValue(field: Field, value: boolean | number | string): void {
    const group = settingsState.current?.[field.group];
    if (typeof group !== "object" || group === null) return;
    setSettings({ [field.group]: { ...group, [field.key]: value } });
  }

  onMount(() => {
    const stopping = startStores(["settings", "nowPlaying", "palette", "beat"]).then((stop) => {
      if (settingsState.current) applyGlassSettings(settingsState.current.glass);
      isReady = true;
      return stop;
    });
    return () => {
      stopping.then((stop) => stop());
    };
  });
</script>

{#if isReady}
  <Backdrop />
  <main class="settings" use:glass={{ radius: 28, variant: "menu" }}>
    <nav>
      <h1>{t("settings")}</h1>
      {#each sections as entry (entry.id)}
        <button class:active={entry.id === activeId} onclick={() => (activeId = entry.id)}>
          {t(entry.label)}
        </button>
      {/each}
    </nav>
    <section>
      <h2>{t(section.label)}</h2>
      {#each section.fields as field (`${field.group}.${field.key}`)}
        <FieldRow {field} value={readValue(field)} onchange={(value) => writeValue(field, value)} />
      {/each}
      {#if section.id === "playlists"}
        <PlaylistsPanel />
      {/if}
    </section>
  </main>
{/if}

<style>
  .settings {
    display: grid;
    grid-template-columns: 200px 1fr;
    gap: var(--space-5);
    height: 100%;
    padding: var(--space-5);
  }

  nav {
    display: grid;
    align-content: start;
    gap: var(--space-1);
  }

  h1,
  h2 {
    margin: 0 0 var(--space-3);
    font-size: 18px;
  }

  nav button {
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  nav button:hover,
  nav button.active {
    background: rgba(255, 255, 255, 0.14);
  }

  section {
    overflow-y: auto;
  }
</style>
