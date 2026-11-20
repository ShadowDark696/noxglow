<script lang="ts">
  import { onMount } from "svelte";
  import { interpolatedPositionMs, nowPlaying } from "@/lib/stores/nowPlaying.svelte";

  interface Props {
    url: string;
    hidden?: boolean;
    onfail?: (url: string) => void;
  }

  let { url, hidden = false, onfail }: Props = $props();
  let frame = $state<HTMLIFrameElement>();
  let isShowing = $state(false);

  $effect(() => {
    void url;
    isShowing = false;
  });

  function onMessage(event: MessageEvent): void {
    if (!frame || event.source !== frame.contentWindow) return;
    if (event.data?.t === "playing") isShowing = true;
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
    addEventListener("message", onMessage);
    return () => {
      clearInterval(timer);
      removeEventListener("message", onMessage);
    };
  });

  $effect(() => {
    void nowPlaying.isPlaying;
    send();
  });
</script>

<iframe
  bind:this={frame}
  class:hidden
  class:waiting={!isShowing}
  src={url}
  title=""
  allow="autoplay; encrypted-media"
  onload={send}
></iframe>

<style>
  iframe {
    position: fixed;
    inset: 0;
    z-index: -2;
    width: 100%;
    height: 100%;
    border: 0;
    pointer-events: none;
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
