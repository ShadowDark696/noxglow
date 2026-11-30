<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import Aurora from "@/lib/gl/Backdrop.svelte";
  import { hiResArtwork } from "@/lib/gl/artwork";
  import YoutubeFrame from "@/lib/gl/YoutubeFrame.svelte";
  import { syncVideo } from "@/lib/gl/videoSync";
  import { startStores } from "@/lib/stores/bootstrap";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { powerState } from "@/lib/stores/power.svelte";
  import { wallpaperState } from "@/lib/stores/wallpaper.svelte";

  let video = $state<HTMLVideoElement>();

  const settings = $derived(settingsState.current?.wallpaper);
  let failedUrl = $state<string | null>(null);

  const isCovered = $derived(
    (settingsState.current?.performance.singleVideo ?? true) &&
      (settingsState.current?.player.enabled ?? false),
  );
  const wanted = $derived(
    settings?.enabled && settings.useMusicVideo && !isCovered ? wallpaperState.media : null,
  );
  const media = $derived(wanted && wanted.url !== failedUrl ? wanted : null);
  const isVideoAllowed = $derived(!powerState.onBattery && !powerState.fullscreenApp);
  const fallback = $derived(settings?.fallback ?? "aurora");
  const artwork = $derived(nowPlaying.track?.artworkUrl ?? null);
  const sharpArtwork = $derived(artwork ? hiResArtwork(artwork) : null);
  let sharpFailed = $state<string | null>(null);

  $effect(() => {
    if (!video) return;
    void media?.url;
    if (nowPlaying.isPlaying && isVideoAllowed) video.play().catch(() => undefined);
    else video.pause();
  });

  $effect(() => {
    if (video) return syncVideo(video);
  });

  onMount(() => {
    const stopping = startStores(["settings", "nowPlaying", "palette", "beat", "wallpaper", "power"]);
    return () => {
      stopping.then((stop) => stop());
    };
  });
</script>

{#if settings?.enabled}
  <div class="wallpaper">
    <div class="base">
      {#if artwork}
        <img class="blurred" src={artwork} alt="" />
      {/if}
    </div>
    {#key media?.url ?? artwork}
      <div class="layer" in:fade={{ duration: 900 }} out:fade={{ duration: 250 }}>
        {#if media?.kind === "video" && isVideoAllowed && media.url.includes("/embed?v=")}
          <YoutubeFrame url={media.url} onfail={(url) => (failedUrl = url)} />
        {:else if media?.kind === "video" && isVideoAllowed}
          <video bind:this={video} src={media.url} autoplay muted loop playsinline></video>
        {:else if media?.kind === "image"}
          <img src={media.url} alt="" />
        {:else if artwork && sharpArtwork}
          {#key artwork}
            <div class="scene">
              <img class="blurred" src={artwork} alt="" />
              <img
                class="drift"
                src={sharpFailed === sharpArtwork ? artwork : sharpArtwork}
                alt=""
                onerror={() => (sharpFailed = sharpArtwork)}
              />
              <div class="shade"></div>
            </div>
          {/key}
        {:else if fallback === "aurora"}
          <Aurora />
        {:else if fallback === "artwork-blur" && artwork}
          <img class="blurred" src={artwork} alt="" />
        {/if}
      </div>
    {/key}
    <div class="dim" style:opacity={0.8 * (settings.darkness ?? 0.5)}></div>
  </div>
{/if}

<style>
  .wallpaper {
    position: fixed;
    inset: 0;
    overflow: hidden;
  }

  .layer {
    position: fixed;
    inset: 0;
  }

  .dim {
    position: fixed;
    inset: 0;
    background: #000;
    pointer-events: none;
  }

  .base {
    position: fixed;
    inset: 0;
    z-index: -3;
    overflow: hidden;
    background: #0b0912;
  }

  video,
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    animation: fade-in var(--duration-slow) var(--ease-out);
  }

  .blurred {
    transform: scale(1.2);
    filter: blur(60px) saturate(1.3);
  }

  .scene {
    position: fixed;
    inset: 0;
    animation: fade-in 900ms var(--ease-out);
  }

  .scene img {
    position: absolute;
    inset: 0;
  }

  .drift {
    animation:
      fade-in 900ms var(--ease-out),
      drift 38s ease-in-out infinite alternate;
  }

  .shade {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(ellipse at center, transparent 45%, rgba(0, 0, 0, 0.45) 100%),
      linear-gradient(to bottom, rgba(0, 0, 0, 0.15), rgba(0, 0, 0, 0.35));
  }

  @keyframes drift {
    from {
      transform: scale(1.04) translate(-1%, -1%);
    }
    to {
      transform: scale(1.14) translate(1.5%, 1%);
    }
  }

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
</style>
