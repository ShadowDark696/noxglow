<script lang="ts">
  import type { ArtistPage, Track } from "@shared/contract";
  import { onMount } from "svelte";
  import { glass } from "@/lib/glass/glassAction";
  import { t } from "@/lib/i18n/index.svelte";
  import { artistPage, playTrack } from "@/lib/ipc/client";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { closePanel, ui } from "@/lib/stores/ui.svelte";
  import Cover from "@/lib/ui/Cover.svelte";
  import Icon from "@/lib/ui/Icon.svelte";

  let detail = $state<ArtistPage | null>(null);
  let loaded = $state(false);

  onMount(async () => {
    if (!ui.artist) {
      loaded = true;
      return;
    }
    detail = await artistPage(ui.artist).catch(() => null);
    loaded = true;
  });

  function start(track: Track | undefined): void {
    if (track) playTrack(track).then(closePanel);
  }

  function shuffle(): void {
    const songs = detail?.topSongs ?? [];
    start(songs[Math.floor(Math.random() * songs.length)]);
  }

  function clock(ms: number): string {
    if (ms <= 0) return "";
    const seconds = Math.floor(ms / 1000);
    return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
  }
</script>

<div class="artist" use:glass={{ radius: 28, variant: "panel" }}>
  <button type="button" class="close" aria-label={t("close")} onclick={closePanel}>×</button>
  <aside>
    <Cover url={detail?.imageUrl || null} title={detail?.name ?? ui.artist} radius={20} size={170} />
    <h2>{detail?.name ?? ui.artist}</h2>
    {#if detail?.bio}
      <p class="bio">{detail.bio}</p>
    {/if}
    <div class="buttons">
      <button
        type="button"
        class="main"
        disabled={!detail?.topSongs.length}
        onclick={() => start(detail?.topSongs[0])}
      >
        <Icon name="play" size={13} filled /> Play
      </button>
      <button type="button" class="second" disabled={!detail?.topSongs.length} onclick={shuffle}>
        <Icon name="shuffle" size={13} /> Shuffle
      </button>
    </div>
  </aside>
  <section>
    <h3>{t("artistTopSongs")}</h3>
    {#if loaded && !detail}
      <p class="empty">{t("artistEmpty")}</p>
    {:else if detail}
      <ul>
        {#each detail.topSongs as track (track.id)}
          {@const isCurrent = nowPlaying.track?.title === track.title}
          <li>
            <button type="button" class:current={isCurrent} onclick={() => start(track)}>
              <Cover url={track.artworkUrl} title={track.title} size={38} radius={7} />
              <span class="text">
                <span class="title">{track.title}</span>
                <span class="meta">{track.album}</span>
              </span>
              <span class="time">{clock(track.durationMs)}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  .artist {
    position: relative;
    display: grid;
    grid-template-columns: 200px 1fr;
    gap: 26px;
    width: min(680px, 94vw);
    height: 360px;
    padding: 22px 18px 18px 24px;
    color: #fff;
  }

  .close {
    position: absolute;
    top: 14px;
    right: 14px;
    z-index: 1;
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.14);
    color: inherit;
    font-size: 16px;
    line-height: 1;
    cursor: pointer;
  }

  aside {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }

  h2 {
    margin: 8px 0 0;
    overflow: hidden;
    font-size: 24px;
    font-weight: 800;
    letter-spacing: -0.02em;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .bio {
    display: -webkit-box;
    margin: 0;
    overflow: hidden;
    font-size: 11.5px;
    line-height: 1.45;
    color: rgba(255, 255, 255, 0.72);
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }

  .buttons {
    display: flex;
    gap: 8px;
    margin-top: auto;
  }

  .buttons button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 8px 16px;
    border: 0;
    border-radius: 999px;
    font: inherit;
    font-size: 12.5px;
    font-weight: 700;
    cursor: pointer;
  }

  .buttons button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .main {
    background: #fff;
    color: #111;
  }

  .second {
    background: rgba(255, 255, 255, 0.14);
    color: #fff;
  }

  section {
    display: grid;
    grid-template-rows: auto 1fr;
    min-height: 0;
  }

  h3 {
    margin: 2px 0 10px;
    font-size: 17px;
    font-weight: 800;
  }

  ul {
    min-height: 0;
    margin: 0;
    padding: 0 4px 0 0;
    overflow-y: auto;
    list-style: none;
    scrollbar-width: none;
  }

  li button {
    display: grid;
    grid-template-columns: 38px 1fr auto;
    gap: 12px;
    align-items: center;
    width: 100%;
    padding: 6px 10px 6px 6px;
    border: 0;
    border-radius: 12px;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  li button:hover {
    background: rgba(255, 255, 255, 0.08);
  }

  li button.current {
    background: rgba(255, 255, 255, 0.12);
    box-shadow: inset 0 0 0 1.5px oklch(from var(--np-accent) 0.8 max(c, 0.1) h / 0.8);
  }

  .text {
    display: grid;
    min-width: 0;
  }

  .title {
    overflow: hidden;
    font-size: 13px;
    font-weight: 650;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .meta,
  .time {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.55);
  }

  .empty {
    margin: 0;
    font-size: 12.5px;
    color: rgba(255, 255, 255, 0.6);
  }
</style>
