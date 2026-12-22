<script lang="ts">
  import type { Playlist, SmartList, SmartRules, Track } from "@shared/contract";
  import { onMount } from "svelte";
  import { flip } from "svelte/animate";
  import {
    deleteSmartList,
    likedTracks,
    playTrack,
    queueAdd,
    saveSmartList,
    smartListTracks,
    smartLists,
  } from "@/lib/ipc/client";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { openSongMenu } from "@/lib/stores/songMenu.svelte";
  import {
    createPlaylist,
    exportPlaylistFile,
    importPlaylistFile,
    importPlaylistFromUrl,
    pullWebPlaylists,
    loadPlaylists,
    playlistsState,
    removePlaylist,
    updatePlaylist,
  } from "@/lib/stores/playlists.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import Switch from "@/lib/ui/Switch.svelte";
  import { popOut } from "@/lib/ui/motion";

  interface Props {
    embedded?: boolean;
  }

  let { embedded = false }: Props = $props();

  let name = $state("");
  let url = $state("");
  let favorites = $state<Track[]>([]);

  async function submitName(): Promise<void> {
    if (!name.trim()) return;
    await createPlaylist(name.trim());
    name = "";
  }

  async function submitUrl(): Promise<void> {
    if (!url.trim()) return;
    await importPlaylistFromUrl(url.trim());
    url = "";
  }

  let webState = $state<"idle" | "busy" | "failed">("idle");

  async function pullAccount(): Promise<void> {
    webState = "busy";
    webState = await pullWebPlaylists()
      .then(() => "idle" as const)
      .catch(() => "failed" as const);
  }

  let fileNote = $state("");

  async function importFile(): Promise<void> {
    fileNote = "";
    await importPlaylistFile().catch(() => (fileNote = t("m3uFailed")));
  }

  async function exportFile(playlist: Playlist): Promise<void> {
    fileNote = "";
    const count = await exportPlaylistFile(playlist).catch(() => {
      fileNote = t("m3uFailed");
      return null;
    });
    if (count !== null) fileNote = t("m3uExported", { count: String(count), name: playlist.name });
  }

  async function addCurrent(id: string): Promise<void> {
    const track = nowPlaying.track;
    const playlist = playlistsState.items.find((entry) => entry.id === id);
    if (!track || !playlist || playlist.readOnly) return;
    await updatePlaylist({ ...playlist, tracks: [...playlist.tracks, track] });
  }

  function surface(node: HTMLElement) {
    if (embedded) return;
    return glass(node, { radius: 26, variant: "menu" });
  }

  let smart = $state<SmartList[]>([]);
  let smartName = $state("");
  let smartGenre = $state("");
  let smartYearFrom = $state("");
  let smartYearTo = $state("");
  let smartMinutesFrom = $state("");
  let smartMinutesTo = $state("");
  let smartPlays = $state("");
  let smartPlaysMax = $state("");
  let smartNever = $state(false);

  function numberOrNull(value: string): number | null {
    const parsed = Number(value.trim());
    return value.trim() !== "" && Number.isFinite(parsed) ? parsed : null;
  }

  function minutesOrNull(value: string): number | null {
    const parsed = numberOrNull(value);
    return parsed === null ? null : Math.round(parsed * 60_000);
  }

  function smartRules(): SmartRules {
    return {
      genre: smartGenre.trim() || null,
      yearMin: numberOrNull(smartYearFrom),
      yearMax: numberOrNull(smartYearTo),
      durationMinMs: minutesOrNull(smartMinutesFrom),
      durationMaxMs: minutesOrNull(smartMinutesTo),
      playsMin: numberOrNull(smartPlays),
      playsMax: numberOrNull(smartPlaysMax),
      neverPlayed: smartNever,
    };
  }

  async function refreshSmart(): Promise<void> {
    smart = await smartLists().catch(() => smart);
  }

  async function saveSmart(): Promise<void> {
    if (!smartName.trim()) return;
    smart = await saveSmartList({
      id: `smart:${Date.now()}`,
      name: smartName.trim(),
      rules: smartRules(),
    }).catch(() => smart);
    smartName = "";
    smartGenre = "";
    smartYearFrom = "";
    smartYearTo = "";
    smartMinutesFrom = "";
    smartMinutesTo = "";
    smartPlays = "";
    smartPlaysMax = "";
    smartNever = false;
  }

  async function playSmart(list: SmartList): Promise<void> {
    const tracks = await smartListTracks(list.id).catch(() => []);
    const [first, ...rest] = tracks;
    if (!first) return;
    await playTrack(first);
    for (const track of rest.slice(0, 300)) await queueAdd(track, false);
  }

  async function removeSmart(id: string): Promise<void> {
    smart = await deleteSmartList(id).catch(() => smart);
  }

  $effect(() => {
    void nowPlaying.liked;
    void nowPlaying.track?.id;
    likedTracks()
      .then((tracks) => (favorites = tracks))
      .catch(() => {});
  });

  onMount(() => {
    void loadPlaylists();
    void refreshSmart();
  });
</script>

<div class="panel" class:embedded use:surface>
  <form class="field" style:--k={0} onsubmit={(event) => (event.preventDefault(), submitName())}>
    <input bind:value={name} placeholder={t("newPlaylist")} />
    <button class="round" type="submit" aria-label={t("save")} disabled={!name.trim()}>
      <Icon name="plus" size={17} />
    </button>
  </form>
  <form class="field" style:--k={1} onsubmit={(event) => (event.preventDefault(), submitUrl())}>
    <input bind:value={url} placeholder={t("importPlaylist")} />
    <button class="pill" type="submit" disabled={!url.trim()}>{t("import")}</button>
  </form>
  <button class="pill account" style:--k={1} disabled={webState === "busy"} onclick={pullAccount}>
    {webState === "busy"
      ? t("webPlaylistsBusy")
      : webState === "failed"
        ? t("webPlaylistsFailed")
        : t("webPlaylists")}
  </button>
  <button class="pill account" style:--k={1} onclick={importFile}>{t("importM3u")}</button>
  {#if fileNote}
    <p class="note" style:--k={1}>{fileNote}</p>
  {/if}
  {#if favorites.length > 0}
    <h3 style:--k={2}>
      <span class="heart"><Icon name="heart" size={13} filled /></span>
      {t("favorites")}
      <i>{favorites.length}</i>
    </h3>
    <ul class="favorites">
      {#each favorites as track, index (track.id)}
        <li animate:flip={{ duration: 360 }} out:popOut style:--k={index + 3}>
          <button
            class="song"
            class:active={track.id === nowPlaying.track?.id}
            onclick={() => playTrack(track)}
            oncontextmenu={(event) => openSongMenu(event, track)}
          >
            <Cover url={track.artworkUrl} title={track.title} size={34} radius={8} />
            <span class="text">
              <strong>{track.title}</strong>
              <small>{track.artist}</small>
            </span>
            {#if track.id === nowPlaying.track?.id}
              <span class="dot" class:playing={nowPlaying.isPlaying}></span>
            {/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if playlistsState.items.length === 0}
    <p style:--k={3}>{t("empty")}</p>
  {:else}
    <ul class="lists">
      {#each playlistsState.items as playlist, index (playlist.id)}
        <li animate:flip={{ duration: 360 }} out:popOut style:--k={index + 3}>
          <span class="list-name">
            {playlist.name} <i>{playlist.tracks.length}</i>
            {#if playlist.readOnly}<em class="badge">{t("fromAccount")}</em>{/if}
          </span>
          {#if !playlist.readOnly}
            <button class="ghost" onclick={() => addCurrent(playlist.id)} aria-label={t("addToPlaylist")}>
              <Icon name="plus" size={15} />
            </button>
          {/if}
          <button class="ghost m3u" onclick={() => exportFile(playlist)} aria-label={t("exportM3u")}>
            M3U
          </button>
          {#if !playlist.readOnly}
            <button class="ghost danger" onclick={() => removePlaylist(playlist.id)} aria-label={t("delete")}>
              <Icon name="close" size={14} />
            </button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  <h3 style:--k={4}>{t("smartLists")}</h3>
  <form class="field" style:--k={4} onsubmit={(event) => (event.preventDefault(), saveSmart())}>
    <input bind:value={smartName} placeholder={t("smartName")} />
    <button class="round" type="submit" aria-label={t("save")} disabled={!smartName.trim()}>
      <Icon name="plus" size={17} />
    </button>
  </form>
  <div class="rules" style:--k={5}>
    <label class="field wide"><input bind:value={smartGenre} placeholder={t("smartGenre")} /></label>
    <label class="field"><input bind:value={smartYearFrom} placeholder={t("smartYearMin")} /></label>
    <label class="field"><input bind:value={smartYearTo} placeholder={t("smartYearMax")} /></label>
    <label class="field">
      <input bind:value={smartMinutesFrom} placeholder={t("smartMinutesMin")} />
    </label>
    <label class="field">
      <input bind:value={smartMinutesTo} placeholder={t("smartMinutesMax")} />
    </label>
    <label class="field"><input bind:value={smartPlays} placeholder={t("smartPlaysMin")} /></label>
    <label class="field"><input bind:value={smartPlaysMax} placeholder={t("smartPlaysMax")} /></label>
  </div>
  <div class="toggle" style:--k={5}>
    <span>{t("smartNeverPlayed")}</span>
    <Switch checked={smartNever} label={t("smartNeverPlayed")} onchange={(value) => (smartNever = value)} />
  </div>
  {#if smart.length === 0}
    <p style:--k={5}>{t("smartEmpty")}</p>
  {:else}
    <ul class="lists">
      {#each smart as list, index (list.id)}
        <li style:--k={index + 5}>
          <button class="list-name smart" onclick={() => playSmart(list)}>
            {list.name} <i>{list.count ?? 0}</i>
          </button>
          <button class="ghost danger" onclick={() => removeSmart(list.id)} aria-label={t("delete")}>
            <Icon name="close" size={14} />
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  @keyframes item-in {
    from {
      opacity: 0;
      transform: translate3d(-8px, 6px, 0);
      filter: blur(5px);
    }
  }

  .panel {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    width: 360px;
    padding: 14px;
  }

  .badge {
    margin-left: 6px;
    padding: 1px 7px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    font-size: 10px;
    font-style: normal;
    opacity: 0.75;
  }

  .panel.embedded {
    width: 100%;
    padding: 0;
  }

  .panel.embedded .field {
    padding: 0;
    border-bottom: 1px solid rgba(232, 228, 242, 0.24);
    border-radius: 0;
    background: none;
    box-shadow: none;
  }

  .panel.embedded .field:focus-within {
    border-color: var(--moon-lit);
  }

  .panel.embedded .rules {
    gap: 6px 24px;
  }

  .panel.embedded h3 {
    margin: 26px 0 0;
    color: var(--ink);
    font-family: var(--serif);
    font-size: 20px;
    font-weight: 400;
    letter-spacing: 0;
    text-transform: none;
  }

  .panel.embedded .pill,
  .panel.embedded .round {
    width: auto;
    justify-self: start;
    border-radius: 6px;
    background: rgba(232, 228, 242, 0.1);
    box-shadow: none;
    color: var(--ink);
    font-weight: 500;
  }

  .panel.embedded .round {
    width: 34px;
    background: none;
  }

  .panel.embedded .pill:hover:not(:disabled) {
    background: rgba(232, 228, 242, 0.18);
    transform: none;
  }

  .panel.embedded .song,
  .panel.embedded .lists li {
    border-radius: 5px;
  }

  .field,
  h3,
  p,
  li {
    animation: item-in 440ms var(--ease-out) both;
    animation-delay: calc(min(var(--k), 14) * 32ms);
  }

  .field {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 4px 4px 16px;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.35);
    transition:
      background 240ms var(--ease-out),
      box-shadow 240ms var(--ease-out);
  }

  .field:focus-within {
    background: rgba(255, 255, 255, 0.12);
    box-shadow:
      inset 0 1px 2px rgba(0, 0, 0, 0.35),
      0 0 0 1.5px oklch(from var(--np-accent) 0.8 max(c, 0.12) h / 0.8),
      0 0 22px oklch(from var(--np-accent) 0.7 max(c, 0.12) h / 0.3);
  }

  input {
    flex: 1;
    min-width: 0;
    height: 34px;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: 14px;
    outline: none;
  }

  input::placeholder {
    color: rgba(255, 255, 255, 0.42);
  }

  button {
    border: 0;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .round,
  .account {
    width: 100%;
    font-size: 12px;
  }

  .pill {
    display: grid;
    place-items: center;
    height: 34px;
    border-radius: var(--radius-pill);
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.95), rgba(228, 232, 240, 0.85));
    color: #111116;
    font-size: 13px;
    font-weight: 700;
    box-shadow: 0 2px 10px rgba(0, 0, 0, 0.3);
    transition:
      transform 380ms cubic-bezier(0.34, 1.6, 0.5, 1),
      opacity 200ms var(--ease-out);
  }

  .round {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    background: transparent;
  }

  .pill {
    padding: 0 16px;
  }

  .round:hover:not(:disabled) {
    transform: rotate(90deg) scale(1.08);
  }

  .pill:hover:not(:disabled) {
    transform: scale(1.05);
  }

  .round:disabled,
  .pill:disabled {
    opacity: 0.35;
    cursor: default;
  }

  h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 6px 0 0;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.6);
  }

  .heart {
    display: grid;
    color: oklch(from var(--np-accent) 0.8 max(c, 0.14) h);
  }

  i {
    font-size: 11px;
    font-style: normal;
    font-weight: 700;
    padding: 1px 7px;
    border-radius: var(--radius-pill);
    background: rgba(255, 255, 255, 0.1);
    color: rgba(255, 255, 255, 0.7);
  }

  ul {
    display: grid;
    gap: 2px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .favorites {
    max-height: 240px;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.18) transparent;
  }

  .song {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 5px 10px 5px 5px;
    border-radius: 14px;
    background: transparent;
    text-align: left;
    transition:
      background 220ms var(--ease-out),
      transform 320ms cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .song:hover {
    background: rgba(255, 255, 255, 0.09);
    transform: translateX(3px);
  }

  .song.active {
    background: linear-gradient(90deg, oklch(from var(--np-accent) 0.7 max(c, 0.1) h / 0.28), transparent);
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  strong,
  small {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  strong {
    font-size: 13.5px;
    font-weight: 650;
  }

  .active strong {
    color: oklch(from var(--np-accent) 0.86 max(c, 0.12) h);
  }

  small {
    font-size: 11.5px;
    color: rgba(255, 255, 255, 0.55);
  }

  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: oklch(from var(--np-accent) 0.82 max(c, 0.14) h);
    box-shadow: 0 0 10px oklch(from var(--np-accent) 0.8 max(c, 0.14) h);
  }

  .dot.playing {
    animation: pulse 1.2s ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      transform: scale(1.6);
      opacity: 0.6;
    }
  }

  .rules {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
    animation: item-in 440ms var(--ease-out) both;
    animation-delay: calc(min(var(--k), 14) * 32ms);
  }

  .rules .field {
    padding-left: 12px;
  }

  .rules .wide {
    grid-column: 1 / -1;
  }

  .toggle {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 13px;
    color: rgba(255, 255, 255, 0.72);
  }

  .list-name.smart {
    padding: 0;
    background: transparent;
    text-align: left;
  }

  .list-name.smart:hover {
    color: oklch(from var(--np-accent) 0.86 max(c, 0.12) h);
  }

  .lists li {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 4px 4px 12px;
    border-radius: 14px;
    transition: background 220ms var(--ease-out);
  }

  .lists li:hover {
    background: rgba(255, 255, 255, 0.07);
  }

  .list-name {
    flex: 1;
    font-size: 13.5px;
    font-weight: 600;
  }

  .ghost {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: transparent;
    opacity: 0.6;
    transition:
      opacity 200ms var(--ease-out),
      background 200ms var(--ease-out),
      transform 320ms cubic-bezier(0.34, 1.6, 0.5, 1);
  }

  .ghost:hover {
    opacity: 1;
    background: rgba(255, 255, 255, 0.14);
    transform: scale(1.1);
  }

  .ghost.m3u {
    width: auto;
    padding: 0 8px;
    border-radius: 999px;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.08em;
  }

  .ghost.danger:hover {
    background: rgba(255, 80, 90, 0.25);
  }

  .note {
    font-size: 12px;
  }

  p {
    margin: 0;
    font-size: 13px;
    color: rgba(255, 255, 255, 0.5);
  }
</style>
