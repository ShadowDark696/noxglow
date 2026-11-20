<script lang="ts">
  import { onMount } from "svelte";
  import Aurora from "@/lib/gl/Backdrop.svelte";
  import YoutubeFrame from "@/lib/gl/YoutubeFrame.svelte";
  import { syncVideo } from "@/lib/gl/videoSync";
  import { startStores } from "@/lib/stores/bootstrap";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { powerState, wallpaperState } from "@/lib/stores/wallpaper.svelte";

  let video = $state<HTMLVideoElement>();

  const settings = $derived(settingsState.current?.wallpaper);
  let failedUrl = $state<string | null>(null);

  const wanted = $derived(settings?.enabled && settings.useMusicVideo ? wallpaperState.media : null);
  const media = $derived(wanted && wanted.url !== failedUrl ? wanted : null);
  const isVideoAllowed = $derived(!powerState.onBattery && !powerState.fullscreenApp);
  const fallback = $derived(settings?.fallback ?? "aurora");
  const artwork = $derived(nowPlaying.track?.artworkUrl ?? null);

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
    const stopping = startStores(["settings", "nowPlaying", "palette", "beat", "wallpaper"]);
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
    {#if media?.kind === "video" && isVideoAllowed && media.url.includes("/embed?v=")}
      <YoutubeFrame url={media.url} onfail={(url) => (failedUrl = url)} />
    {:else if media?.kind === "video" && isVideoAllowed}
      <video bind:this={video} src={media.url} autoplay muted loop playsinline></video>
    {:else if media?.kind === "image"}
      <img src={media.url} alt="" />
    {:else if fallback === "aurora"}
      <Aurora />
    {:else if fallback === "artwork-blur" && artwork}
      <img class="blurred" src={artwork} alt="" />
    {/if}
  </div>
{/if}

<style>
  .wallpaper {
    position: fixed;
    inset: 0;
    overflow: hidden;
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

  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
</style>
