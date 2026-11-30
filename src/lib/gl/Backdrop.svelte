<script lang="ts">
  import { onMount } from "svelte";
  import { glassContext } from "@/lib/glass/glassContext";
  import { WebglGlassBackdrop } from "@/lib/glass/webglGlass";
  import { beat } from "@/lib/stores/beat";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";
  import { palette } from "@/lib/stores/palette.svelte";
  import { settingsState } from "@/lib/stores/settings.svelte";
  import { wallpaperState } from "@/lib/stores/wallpaper.svelte";
  import ArtworkScene from "./ArtworkScene.svelte";
  import { Aurora } from "./aurora";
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

  let failedUrl = $state<string | null>(null);

  const wanted = $derived(!still && settingsState.current?.wallpaper.enabled ? wallpaperState.media : null);
  const media = $derived(wanted && wanted.url !== failedUrl ? wanted : null);
  const fallback = $derived(settingsState.current?.wallpaper.fallback ?? "system");
  const sceneArt = $derived(scene && !media ? (nowPlaying.track?.artworkUrl ?? null) : null);
  const art = $derived(
    !media && !sceneArt && (fallback === "artwork-blur" || wallpaperState.isSwitching)
      ? (nowPlaying.track?.artworkUrl ?? null)
      : null,
  );
  const isDirect = $derived(glassContext.mode !== "webgl");

  function drawFrame(): void {
    if (media && mediaElement) surface.draw(mediaElement);
    else if (art && artElement) surface.draw(artElement, 120);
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
    const beatTimer = setInterval(() => {
      if (!isDirect) aurora.setBeat(beat.bass);
    }, 33);
    return () => {
      clearInterval(beatTimer);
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
      <ArtworkScene artwork={sceneArt} {dim} />
    {/key}
  {/if}
  {#if glassCanvas}
    <div use:mountCanvas={glassCanvas}></div>
  {/if}
  {#if media?.kind === "image"}
    <img bind:this={mediaElement} class="media" class:hidden={!isDirect} src={media.url} alt="" />
  {:else if media?.kind === "video" && media.url.includes("/embed?v=")}
    <YoutubeFrame url={media.url} hidden={!isDirect} onfail={(url) => (failedUrl = url)} />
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
    ></video>
  {/if}
  {#if art}
    <img bind:this={artElement} class="media blurred" class:hidden={!isDirect} src={art} alt="" />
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
