<script lang="ts">
  import type { Track } from "@shared/contract";
  import { queueAdd } from "@/lib/ipc/client";
  import { library } from "@/lib/stores/library.svelte";

  const RESCUE = "noxglow-queue-rescue";
  const DONE = "noxglow-queue-rescued";
  const SESSION = "noxglow-session";
  const SETTLE_MS = 12000;
  const FRESH_MS = 6 * 60 * 60 * 1000;
  const LIMIT = 40;

  interface Saved {
    at: number;
    items: Track[];
  }

  function read(): Saved | null {
    try {
      const saved = JSON.parse(localStorage.getItem(RESCUE) ?? "null") as Saved | null;
      if (!saved || Date.now() - saved.at > FRESH_MS || saved.items.length === 0) return null;
      return saved;
    } catch {
      return null;
    }
  }

  const isFinished = localStorage.getItem(DONE) === "1";
  const isFreshLaunch = sessionStorage.getItem(SESSION) === null;
  sessionStorage.setItem(SESSION, "1");
  const saved = !isFinished && isFreshLaunch ? read() : null;
  let isRestoring = saved !== null;

  $effect(() => {
    const items = $state.snapshot(library.upNext);
    if (isRestoring || items.length === 0 || localStorage.getItem(DONE) === "1") return;
    localStorage.setItem(RESCUE, JSON.stringify({ at: Date.now(), items }));
  });

  $effect(() => {
    if (!saved) return;
    const timer = setTimeout(async () => {
      const present = new Set(library.upNext.map((track) => track.id));
      const missing = saved.items.slice(0, LIMIT).filter((track) => !present.has(track.id));
      for (const track of missing) await queueAdd(track, false).catch(() => undefined);
      localStorage.setItem(DONE, "1");
      localStorage.removeItem(RESCUE);
      isRestoring = false;
    }, SETTLE_MS);
    return () => clearTimeout(timer);
  });
</script>
