<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { syncVideo } from "@/lib/gl/videoSync";
  import { playLive } from "@/lib/tv/liveAudio";
  import { next, playPause, previous } from "@/lib/ipc/client";
  import LyricsStage from "@/lib/lyrics/LyricsStage.svelte";
  import { startStores } from "@/lib/stores/bootstrap";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { wallpaperState } from "@/lib/stores/wallpaper.svelte";

  let video = $state<HTMLVideoElement>();
  let failedUrl = $state<string | null>(null);
  let isReady = $state(false);
  const token = new URLSearchParams(location.search).get("token") ?? "";

  const artwork = $derived(nowPlaying.track?.artworkUrl ?? null);
  const wanted = $derived(wallpaperState.media);
  const media = $derived(
    wanted && wanted.kind !== "video" && wanted.url !== failedUrl && !wanted.url.includes("/embed?v=")
      ? wanted
      : null,
  );
  const hasLyrics = $derived((lyricsState.current?.lines.length ?? 0) > 0);
  const darkness = $derived(settingsState.current?.wallpaper.darkness ?? 0.5);

  const keys: Record<string, () => Promise<unknown>> = {
    Enter: playPause,
    " ": playPause,
    MediaPlayPause: playPause,
    ArrowRight: next,
    MediaTrackNext: next,
    ArrowLeft: previous,
    MediaTrackPrevious: previous,
  };

  $effect(() => {
    if (!video) return;
    void media?.url;
    if (nowPlaying.isPlaying) video.play().catch(() => undefined);
    else video.pause();
  });

  $effect(() => {
    if (video) return syncVideo(video);
  });

  onMount(() => {
    const stopAudio = token ? playLive(`/tv/audio?token=${encodeURIComponent(token)}`) : null;
    const stopping = startStores([
      "settings",
      "nowPlaying",
      "palette",
      "lyrics",
      "wallpaper",
      "viewport",
      "power",
    ]).then((stop) => {
      isReady = true;
      return stop;
    });
    const onKey = (event: KeyboardEvent) => {
      const action = keys[event.key];
      if (!action) return;
      event.preventDefault();
      action().catch(() => undefined);
    };
    addEventListener("keydown", onKey);
    return () => {
      removeEventListener("keydown", onKey);
      stopAudio?.();
      stopping.then((stop) => stop());
    };
  });
</script>

<div class="tv">
  <div class="base">
    {#if artwork}
      <img class="blurred" src={artwork} alt="" />
    {/if}
  </div>
  {#key media?.url ?? artwork}
    <div class="layer" in:fade={{ duration: 900 }} out:fade={{ duration: 250 }}>
      {#if media?.kind === "video"}
        <video
          bind:this={video}
          src={media.url}
          autoplay
          muted
          loop
          playsinline
          onerror={() => (failedUrl = media?.url ?? null)}
        ></video>
      {:else if media?.kind === "image"}
        <img src={media.url} alt="" />
      {/if}
    </div>
  {/key}
  <div class="dim" style:opacity={0.8 * darkness}></div>
  {#if isReady && hasLyrics}
    <div class="stage" transition:fade={{ duration: 400 }}><LyricsStage /></div>
  {/if}
  {#if isReady && nowPlaying.track}
    <footer class="now" class:alone={!hasLyrics}>
      {#if artwork}
        <img src={artwork} alt="" />
      {/if}
      <div class="text">
        <strong>{nowPlaying.track.title}</strong>
        <span>{nowPlaying.track.artist}</span>
      </div>
    </footer>
  {/if}
</div>

<style>
  .tv {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: #05040a;
    color: #fff;
    cursor: none;
  }

  .base,
  .layer,
  .dim {
    position: fixed;
    inset: 0;
  }

  .base {
    overflow: hidden;
    background: #0b0912;
  }

  .dim {
    background: #000;
    pointer-events: none;
  }

  video,
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .blurred {
    width: 8%;
    height: 8%;
    transform: scale(15);
    transform-origin: 0 0;
    filter: blur(3px) saturate(1.3);
  }

  .stage :global(.line) {
    filter: none !important;
    transition: opacity 400ms ease !important;
    transform: none !important;
  }

  .stage :global(.liquid) {
    mask-image: none !important;
  }

  .stage :global(.word),
  .stage :global(.letter) {
    transform: none !important;
    transition: none !important;
  }

  .stage :global(.glow .lead) {
    filter: none !important;
  }

  .stage {
    position: fixed;
    inset: 12% 8% 20%;
    overflow: hidden;
    font-size: 1.7em;
  }

  .now {
    position: fixed;
    bottom: 6vh;
    left: 5vw;
    display: flex;
    gap: 1.4vw;
    align-items: center;
    max-width: 60vw;
    text-shadow: 0 2px 12px rgba(0, 0, 0, 0.6);
    transition:
      transform var(--duration-slow, 420ms) var(--ease-out, ease),
      opacity var(--duration-slow, 420ms) var(--ease-out, ease);
  }

  .now img {
    width: 9vh;
    height: 9vh;
    border-radius: 12px;
    box-shadow: 0 8px 28px rgba(0, 0, 0, 0.5);
  }

  .text {
    display: grid;
    min-width: 0;
  }

  .text strong,
  .text span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .text strong {
    font-size: 3.4vh;
    font-weight: 600;
  }

  .text span {
    font-size: 2.6vh;
    opacity: 0.75;
  }

  .now.alone {
    bottom: 50%;
    left: 50%;
    flex-direction: column;
    text-align: center;
    transform: translate(-50%, 50%);
  }

  .now.alone img {
    width: 42vh;
    height: 42vh;
    border-radius: 24px;
  }

  .now.alone .text strong {
    font-size: 5vh;
  }

  .now.alone .text span {
    font-size: 3.4vh;
  }
</style>
