<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import { setSettings } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import PlaylistsPanel from "@/lib/player/PlaylistsPanel.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import FieldRow from "./FieldRow.svelte";
  import { sections, type Field, type SectionId } from "./schema";

  interface Props {
    onclose?: () => void;
    fill?: boolean;
  }

  let { onclose, fill = false }: Props = $props();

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
</script>

<div
  class="settings"
  class:fill
  use:glass={{ radius: 28, variant: "menu" }}
  role="dialog"
  aria-label={t("settings")}
>
  <nav>
    <h1>{t("settings")}</h1>
    {#each sections as entry (entry.id)}
      <button class:active={entry.id === activeId} onclick={() => (activeId = entry.id)}>
        {t(entry.label)}
      </button>
    {/each}
  </nav>
  <section>
    <header>
      <h2>{t(section.label)}</h2>
      {#if onclose}
        <button class="close" aria-label="Close" onclick={onclose}><Icon name="close" size={16} /></button>
      {/if}
    </header>
    {#each section.fields as field (`${field.group}.${field.key}`)}
      <FieldRow {field} value={readValue(field)} onchange={(value) => writeValue(field, value)} />
    {/each}
    {#if section.id === "playlists"}
      <PlaylistsPanel />
    {/if}
  </section>
</div>

<style>
  .settings {
    display: grid;
    grid-template-columns: 190px 1fr;
    gap: var(--space-5);
    width: min(860px, 92vw);
    height: min(560px, 72vh);
    padding: var(--space-5);
    color: #fff;
  }

  .settings.fill {
    width: 100%;
    height: 100%;
  }

  nav {
    display: grid;
    align-content: start;
    gap: var(--space-1);
  }

  header {
    position: sticky;
    top: 0;
    z-index: 2;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-top: var(--space-1);
    background: linear-gradient(to bottom, rgba(20, 16, 24, 0.92) 70%, transparent);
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

  .close {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    margin-bottom: var(--space-3);
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.1);
    color: inherit;
    cursor: pointer;
  }

  .close:hover {
    background: rgba(255, 255, 255, 0.2);
  }

  section {
    overflow-y: auto;
    padding-right: var(--space-2);
  }
</style>
