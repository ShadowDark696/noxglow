<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { glassContext } from "@/lib/glass/glassContext";
  import { WebglGlassBackdrop } from "@/lib/glass/webglGlass";
  import { beat, followBeat } from "@/lib/stores/beat";
  import { heldArtwork } from "@/lib/stores/heldArtwork.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { showsOwnWallpaper } from "@/lib/stores/ownWallpaper";
  import { palette } from "@/lib/stores/palette.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { wallpaperState } from "@/lib/stores/wallpaper.svelte";
  import ArtworkScene from "./ArtworkScene.svelte";
  import { Aurora } from "./aurora";
  import { homeWallUrl } from "./homeWalls";
  import YoutubeFrame from "./YoutubeFrame.svelte";
  import { MediaSurface } from "./mediaSurface";
  import { syncVideo } from "./videoSync";
  import { mountCanvas } from "./mountCanvas";

  interface Props {
    still?: boolean;
    scene?: boolean;
    dim?: number;
  }

  let { still = false, scene = false, dim = 0 }: Props = $props();

  const aurora = new Aurora();
  const surface = new MediaSurface();
  const glassBackdrop =
    glassContext.mode === "webgl"
      ? new WebglGlassBackdrop(surface.canvas, glassContext.distortion, glassContext.chromatic)
      : null;
  glassContext.backdrop = glassBackdrop;

  let mediaElement = $state<HTMLImageElement | HTMLVideoElement>();
  let artElement = $state<HTMLImageElement>();

  let homeElement = $state<HTMLImageElement>();

  let failedUrl = $state<string | null>(null);
  let shownUrl = $state<string | null>(null);

  const wanted = $derived(!still && showsOwnWallpaper() ? wallpaperState.media : null);
  const media = $derived(wanted && wanted.url !== failedUrl ? wanted : null);
  const fallback = $derived(settingsState.current?.wallpaper.fallback ?? "system");
  const isLoading = $derived(media !== null && shownUrl !== media.url);
  const sceneArt = $derived(scene && (!media || isLoading) ? heldArtwork.url : null);
  const art = $derived(
    !sceneArt && (isLoading || (!media && (fallback === "artwork-blur" || wallpaperState.isSwitching)))
      ? heldArtwork.url
      : null,
  );
  const isDirect = $derived(glassContext.mode !== "webgl");
  const home = $derived(
    !isDirect && !still && !media && !heldArtwork.url && showsOwnWallpaper()
      ? homeWallUrl(settingsState.current?.wallpaper.home)
      : null,
  );

  function drawFrame(): void {
    if (media && mediaElement && !(isLoading && art)) surface.draw(mediaElement);
    else if (art && artElement) surface.draw(artElement, 120);
    else if (home && homeElement?.complete) surface.draw(homeElement);
    else surface.draw(aurora.canvas);
  }

  $effect(() => {
    aurora.setPalette(palette);
  });

  $effect(() => {
    aurora.setActive(!isDirect && !media && !art && fallback !== "system" && nowPlaying.isPlaying);
  });

  $effect(() => {
    if (mediaElement instanceof HTMLVideoElement) {
      void media?.url;
      if (nowPlaying.isPlaying) mediaElement.play().catch(() => undefined);
      else mediaElement.pause();
    }
  });

  $effect(() => {
    if (mediaElement instanceof HTMLVideoElement) return syncVideo(mediaElement);
  });

  $effect(() => {
    if (isDirect) return;
    const stopBeat = followBeat();
    const timer = setInterval(() => aurora.setBeat(beat.bass), 33);
    return () => {
      clearInterval(timer);
      stopBeat();
    };
  });

  onMount(() => {
    const resize = () => {
      aurora.resize(innerWidth, innerHeight);
      surface.resize(innerWidth / 2, innerHeight / 2);
    };
    resize();
    addEventListener("resize", resize);
    aurora.start();
    glassBackdrop?.setFrameHook(drawFrame);
    glassBackdrop?.start();
    return () => {
      removeEventListener("resize", resize);
      glassBackdrop?.stop();
      glassContext.backdrop = null;
      aurora.destroy();
    };
  });

  const glassCanvas = glassBackdrop?.canvas;
  if (glassCanvas) glassCanvas.style.cssText = "position:fixed;inset:0;width:100%;height:100%;z-index:-1";
  aurora.canvas.style.cssText = "position:fixed;inset:0;width:100%;height:100%;z-index:-2";
</script>

<div class="backdrop">
  {#if sceneArt}
    {#key sceneArt}
      <div class="scene" out:fade={{ duration: 700 }}>
        <ArtworkScene artwork={sceneArt} {dim} />
      </div>
    {/key}
  {/if}
  {#if glassCanvas}
    <div use:mountCanvas={glassCanvas}></div>
  {/if}
  {#if media?.kind === "image"}
    <img
      bind:this={mediaElement}
      class="media"
      class:hidden={!isDirect}
      src={media.url}
      alt=""
      onload={() => (shownUrl = media.url)}
    />
  {:else if media?.kind === "video" && media.url.includes("/embed?v=")}
    <YoutubeFrame
      url={media.url}
      hidden={!isDirect}
      onfail={(url) => (failedUrl = url)}
      onshow={(url) => (shownUrl = url)}
    />
  {:else if media?.kind === "video"}
    <video
      bind:this={mediaElement}
      class="media"
      class:hidden={!isDirect}
      src={media.url}
      autoplay
      muted
      loop
      playsinline
      onloadeddata={() => (shownUrl = media.url)}
    ></video>
  {/if}
  {#if art}
    <img bind:this={artElement} class="media blurred" class:hidden={!isDirect} src={art} alt="" />
  {/if}
  {#if home}
    <img bind:this={homeElement} class="media hidden" src={home} alt="" />
  {/if}
  {#if isDirect && (media || art)}
    <div class="scrim"></div>
  {/if}
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: -1;
    pointer-events: none;
  }

  .scene {
    position: fixed;
    inset: 0;
  }

  .media {
    position: fixed;
    inset: 0;
    z-index: -2;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .blurred {
    transform: scale(1.6);
    filter: blur(calc(90 * var(--u, 1px))) saturate(1.35) brightness(0.62);
  }

  .hidden {
    width: 2px;
    height: 2px;
    opacity: 0;
  }

  .scrim {
    position: fixed;
    inset: 0;
    z-index: -1;
    background: rgba(0, 0, 0, 0.1);
  }
</style>
