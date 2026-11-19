<script lang="ts">
  import { glass } from "@/lib/glass/glassAction";
  import { playTrack } from "@/lib/ipc/client";
  import { t } from "@/lib/i18n/index.svelte";
  import { library } from "@/lib/stores/library.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { formatDuration } from "@/lib/time";
  import Cover from "@/lib/ui/Cover.svelte";

  const entries = $derived(nowPlaying.track ? [nowPlaying.track, ...library.upNext] : library.upNext);
  const subtitle = $derived(settingsState.current?.source ?? "auto");
</script>

<aside class="up-next" use:glass={{ radius: 24, variant: "panel" }}>
  <header>
    <strong>{t("continuePlaying")}</strong>
    <span>{subtitle}</span>
  </header>
  <ul>
    {#each entries as track, index (track.id)}
      <li>
        <button
          class:active={index === 0 && nowPlaying.track?.id === track.id}
          onclick={() => playTrack(track)}
        >
          <Cover url={track.artworkUrl} title={track.title} size={40} radius={8} />
          <span class="text">
            <b>{track.title}</b>
            <i>{track.artist}</i>
          </span>
          <time>{formatDuration(track.durationMs)}</time>
        </button>
      </li>
    {/each}
  </ul>
</aside>

<style>
  .up-next {
    display: grid;
    gap: var(--space-3);
    width: 320px;
    max-height: 420px;
    padding: var(--space-4);
    overflow: hidden;
  }

  header {
    display: grid;
  }

  header span {
    font-size: 12px;
    opacity: 0.65;
    text-transform: capitalize;
  }

  ul {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    padding: var(--space-2);
    border: 0;
    border-radius: 14px;
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  button:hover,
  button.active {
    background: rgba(255, 255, 255, 0.14);
  }

  .text {
    display: grid;
    flex: 1;
    min-width: 0;
  }

  b,
  i {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  i {
    font-size: 12px;
    font-style: normal;
    opacity: 0.65;
  }

  time {
    font-size: 11px;
    opacity: 0.6;
  }
</style>
