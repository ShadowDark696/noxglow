<script lang="ts">
  import { onMount } from "svelte";
  import { interpolatedPositionMs, nowPlaying } from "@/lib/stores/nowPlaying.svelte";

  interface Props {
    url: string;
    hidden?: boolean;
    onfail?: (url: string) => void;
    onshow?: (url: string | null) => void;
  }

  const FAIL_AFTER_MS = 20000;
  const UNLOAD_AFTER_MS = 15000;

  let { url, hidden = false, onfail, onshow }: Props = $props();
  let frame = $state<HTMLIFrameElement>();
  let shownUrl = $state<string | null>(null);
  let isVisible = $state(false);
  let isAway = $state(document.visibilityState === "hidden");
  const isShowing = $derived(shownUrl === url);

  function onMessage(event: MessageEvent): void {
    if (!frame || event.source !== frame.contentWindow) return;
    if (event.data?.t === "playing") shownUrl = url;
    if (event.data?.t === "visible") isVisible = Boolean(event.data.v);
    if (event.data?.t === "error") onfail?.(url);
  }

  function send(): void {
    frame?.contentWindow?.postMessage(
      { t: "sync", pos: interpolatedPositionMs() / 1000, playing: nowPlaying.isPlaying },
      "*",
    );
  }

  onMount(() => {
    const timer = setInterval(send, 1000);
    let unload: ReturnType<typeof setTimeout> | undefined;
    const onVisibility = () => {
      clearTimeout(unload);
      if (document.visibilityState === "visible") {
        isAway = false;
        return;
      }
      isVisible = false;
      unload = setTimeout(() => {
        isAway = true;
        shownUrl = null;
      }, UNLOAD_AFTER_MS);
    };
    addEventListener("message", onMessage);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      clearInterval(timer);
      clearTimeout(unload);
      removeEventListener("message", onMessage);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  });

  $effect(() => {
    onshow?.(isShowing && isVisible ? url : null);
  });

  $effect(() => {
    void nowPlaying.isPlaying;
    send();
  });

  $effect(() => {
    const watched = url;
    if (isShowing || isAway) return;
    const timer = setTimeout(() => {
      if (shownUrl !== watched) onfail?.(watched);
    }, FAIL_AFTER_MS);
    return () => clearTimeout(timer);
  });
</script>

{#if !isAway}
  <iframe
    bind:this={frame}
    class:hidden
    class:waiting={!isShowing || !isVisible}
    class:fill={url.includes("&fill=1")}
    src={url}
    title=""
    allow="autoplay; encrypted-media"
    onload={send}
  ></iframe>
{/if}

<style>
  iframe {
    position: fixed;
    inset: 0;
    z-index: -2;
    width: 100%;
    height: 100%;
    border: 0;
    pointer-events: none;
    transition: opacity 400ms ease;
  }

  .fill {
    transform: scale(1.45);
  }

  .waiting {
    opacity: 0;
  }

  .hidden {
    width: 2px;
    height: 2px;
    opacity: 0;
  }
</style>
