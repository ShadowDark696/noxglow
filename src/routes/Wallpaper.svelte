<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import Aurora from "@/lib/gl/Backdrop.svelte";
  import ArtworkScene from "@/lib/gl/ArtworkScene.svelte";
  import YoutubeFrame from "@/lib/gl/YoutubeFrame.svelte";
  import { homeWallUrl } from "@/lib/gl/homeWalls";
  import { glassContext } from "@/lib/glass/glassContext";
  import { syncVideo } from "@/lib/gl/videoSync";
  import { startStores } from "@/lib/stores/bootstrap";
  import { heldArtwork } from "@/lib/stores/heldArtwork.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { showsOwnWallpaper } from "@/lib/stores/ownWallpaper";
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
    showsOwnWallpaper() && settings?.useMusicVideo && !isCovered ? wallpaperState.media : null,
  );
  const media = $derived(wanted && wanted.url !== failedUrl ? wanted : null);
  const isVideoAllowed = $derived(!powerState.onBattery && !powerState.fullscreenApp);
  const fallback = $derived(settings?.fallback ?? "aurora");
  const artwork = $derived(heldArtwork.url);
  const home = $derived(homeWallUrl(settings?.home));
  const isBare = $derived(!artwork && !media);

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
    const stopping = startStores([
      "settings",
      "nowPlaying",
      "palette",
      "wallpaper",
      "power",
      ...(glassContext.mode === "webgl" ? (["beat"] as const) : []),
    ]);
    return () => {
      stopping.then((stop) => stop());
    };
  });
</script>

{#if settings && showsOwnWallpaper()}
  <div class="wallpaper">
    {#if home}
      {#key home}
        <img class="home" src={home} alt="" out:fade={{ duration: 900 }} />
      {/key}
    {/if}
    {#if !isBare}
      <div class="base" transition:fade={{ duration: 900 }}>
        {#if artwork}
          <img class="blurred" src={artwork} alt="" />
        {/if}
      </div>
    {/if}
    {#key media?.url ?? artwork}
      <div class="layer" in:fade={{ duration: 900 }} out:fade={{ duration: 250 }}>
        {#if media?.kind === "video" && isVideoAllowed && media.url.includes("/embed?v=")}
          <YoutubeFrame url={media.url} onfail={(url) => (failedUrl = url)} />
        {:else if media?.kind === "video" && isVideoAllowed}
          <video bind:this={video} src={media.url} autoplay muted loop playsinline></video>
        {:else if media?.kind === "image"}
          <img src={media.url} alt="" />
        {:else if artwork}
          {#if !isCovered}
            {#key artwork}
              <ArtworkScene {artwork} />
            {/key}
          {/if}
        {:else if fallback === "aurora"}
          <Aurora />
        {/if}
      </div>
    {/key}
    <div class="dim" style:opacity={isBare ? 0 : 0.8 * (settings.darkness ?? 0.5)}></div>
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
    transition: opacity 900ms ease;
    pointer-events: none;
  }

  .base {
    position: fixed;
    inset: 0;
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

  .home {
    position: fixed;
    inset: 0;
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
