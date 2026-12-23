import type { BeatFrame } from "@shared/contract";
import { listen, type Unlisten } from "@/lib/ipc/client";

export const beat: BeatFrame = { energy: 0, bass: 0, mid: 0, high: 0, onset: false, bpm: null };

export async function startBeat(): Promise<Unlisten> {
  let stop: Unlisten | null = null;
  let turn = 0;
  const follow = async () => {
    const mine = ++turn;
    if (document.visibilityState === "hidden") {
      stop?.();
      stop = null;
      return;
    }
    if (stop) return;
    const next = await listen("beat", (payload) => Object.assign(beat, payload));
    if (mine === turn) stop = next;
    else next();
  };
  await follow();
  document.addEventListener("visibilitychange", follow);
  return () => {
    turn += 1;
    document.removeEventListener("visibilitychange", follow);
    stop?.();
  };
}
