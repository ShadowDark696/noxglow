<script lang="ts">
  import type { LocalFolderAdded, LocalFolders } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { listen, localFolders, localPickFolder, localRemoveFolder } from "@/lib/ipc/client";

  let library = $state<LocalFolders>({ folders: [], loose: 0 });
  let busy = $state<"adding" | "removing" | null>(null);
  let note = $state("");

  function folderName(path: string): string {
    return path.split(/[\\/]/).filter(Boolean).at(-1) ?? path;
  }

  function songs(count: number): string {
    return count === 1 ? t("folderOneTrack") : t("folderTracks", { n: count });
  }

  function outcome(added: LocalFolderAdded): string {
    if (added.added > 0) return t("folderAdded", { n: added.added });
    if (added.known) return t("folderKnown");
    return added.tracks > 0 ? t("folderNothingNew") : t("folderEmpty");
  }

  async function refresh(): Promise<void> {
    library = await localFolders().catch(() => library);
  }

  async function add(): Promise<void> {
    busy = "adding";
    note = "";
    try {
      const added = await localPickFolder();
      if (added) note = outcome(added);
    } catch {
      note = t("folderFailed");
    }
    await refresh();
    busy = null;
  }

  async function remove(path: string | null): Promise<void> {
    busy = "removing";
    note = "";
    try {
      library = await localRemoveFolder(path);
    } catch {
      note = t("folderRemoveFailed");
      await refresh();
    }
    busy = null;
  }

  onMount(() => {
    void refresh();
    const stop = listen("library-changed", () => void refresh());
    return () => void stop.then((off) => off());
  });
</script>

{#snippet row(name: string, detail: string, count: string, path: string | null)}
  <div class="row">
    <span class="name">
      <b>{name}</b>
      <small title={detail}>{detail}</small>
    </span>
    <span class="count">{count}</span>
    <button
      type="button"
      class="action small"
      disabled={busy !== null}
      aria-label={t("folderRemove", { name })}
      onclick={() => remove(path)}
    >
      {t("remove")}
    </button>
  </div>
{/snippet}

<div class="block">
  <span class="caption">{t("localMusic")}</span>
  <p class="hint">{t("localMusicHint")}</p>
  {#if library.folders.length > 0 || library.loose > 0}
    <div class="rows">
      {#each library.folders as folder (folder.path)}
        {@render row(
          folderName(folder.path),
          folder.path,
          folder.available ? songs(folder.tracks) : t("folderAway"),
          folder.path,
        )}
      {/each}
      {#if library.loose > 0}
        {@render row(t("looseTracks"), t("looseHint"), songs(library.loose), null)}
      {/if}
    </div>
  {/if}
  <div class="line">
    <button type="button" class="action" disabled={busy !== null} onclick={add}>
      {busy === "adding" ? t("folderReading") : t("addFolder")}
    </button>
    <span class="result" role="status">
      {note || (library.folders.length > 0 ? t("folderKeepsFiles") : "")}
    </span>
  </div>
</div>

<style>
  .block {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    padding: 14px 16px;
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.05);
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .hint {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.62);
  }

  .rows {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
    padding: 6px 0;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .name {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  b {
    font-size: 13px;
    font-weight: 600;
  }

  small {
    font-size: 11.5px;
    color: rgba(255, 255, 255, 0.5);
  }

  b,
  small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .count {
    flex: none;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    color: rgba(255, 255, 255, 0.65);
  }

  .line {
    display: flex;
    gap: 12px;
    align-items: center;
  }

  .action {
    flex: none;
    padding: 8px 14px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.06);
    color: inherit;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    transition: background 220ms var(--ease-out);
  }

  .action.small {
    padding: 5px 12px;
    font-size: 12px;
  }

  .action:hover {
    background: rgba(255, 255, 255, 0.14);
  }

  .action:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .result {
    font-size: 12px;
    color: rgba(255, 255, 255, 0.7);
  }
</style>
