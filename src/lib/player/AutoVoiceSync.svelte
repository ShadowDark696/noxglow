<script lang="ts">
  import type { Lyrics } from "@shared/contract";
  import { answerLyricListen, listen, lyricSyncReady, syncLyrics } from "@/lib/ipc/client";
  import { offsetKey } from "@/lib/lyrics/offset";
  import { autoSync } from "@/lib/stores/autoSync.svelte";
  import { lyricsState } from "@/lib/stores/lyrics.svelte";
  import { nowPlaying } from "@/lib/stores/nowPlaying.svelte";

  let lastKey = "";

  $effect(() => {
    const lyrics = lyricsState.current;
    const track = nowPlaying.track;
    if (!autoSync.on || autoSync.busy || !lyrics?.timingDoubtful || !track) return;
    const key = offsetKey(track);
    if (key === lastKey) return;
    lastKey = key;
    run($state.snapshot(lyrics), key);
  });

  $effect(() => {
    const stop = listen("lyric-sync", (status) => {
      if (autoSync.busy && status.stage === "confirm") answerLyricListen(false).catch(() => undefined);
    });
    return () => {
      stop.then((unlisten) => unlisten());
    };
  });

  async function run(lyrics: Lyrics, key: string): Promise<void> {
    if (!(await lyricSyncReady().catch(() => false))) return;
    if (!nowPlaying.track || offsetKey(nowPlaying.track) !== key) return;
    autoSync.busy = true;
    await syncLyrics(lyrics).catch(() => undefined);
    autoSync.busy = false;
  }
</script>
