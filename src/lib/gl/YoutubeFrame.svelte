<script lang="ts">
  import { onMount } from "svelte";
  import { interpolatedPositionMs, nowPlaying } from "@/lib/stores/nowPlaying.svelte";

  let { url, hidden = false }: { url: string; hidden?: boolean } = $props();
  let frame = $state<HTMLIFrameElement>();

  function send(): void {
    frame?.contentWindow?.postMessage(
      { t: "sync", pos: interpolatedPositionMs() / 1000, playing: nowPlaying.isPlaying },
      "*",
    );
  }

  onMount(() => {
    const timer = setInterval(send, 1000);
    return () => clearInterval(timer);
  });

  $effect(() => {
    void nowPlaying.isPlaying;
    send();
  });
</script>

<iframe bind:this={frame} class:hidden src={url} title="" allow="autoplay; encrypted-media" onload={send}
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

  .hidden {
    width: 2px;
    height: 2px;
    opacity: 0;
  }
</style>
