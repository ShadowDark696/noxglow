import type { BeatFrame } from "@shared/contract";
import { listen, type Unlisten } from "@/lib/ipc/client";

export const beat: BeatFrame = { energy: 0, bass: 0, mid: 0, high: 0, onset: false, bpm: null };

const kickers = new Set<() => void>();
let followers = 0;
let stopLevels: (() => void) | null = null;

async function whileVisible(open: () => Promise<Unlisten>): Promise<Unlisten> {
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
    const next = await open();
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

export function startBeat(): Promise<Unlisten> {
  return whileVisible(() =>
    listen("kick", (payload) => {
      beat.bpm = payload.bpm;
      kickers.forEach((run) => run());
    }),
  );
}

export function onKick(run: () => void): () => void {
  kickers.add(run);
  return () => {
    kickers.delete(run);
  };
}

export function followBeat(): () => void {
  followers += 1;
  if (followers === 1) {
    const opening = whileVisible(() => listen("beat", (payload) => Object.assign(beat, payload)));
    stopLevels = () => void opening.then((stop) => stop());
  }
  let isDone = false;
  return () => {
    if (isDone) return;
    isDone = true;
    followers -= 1;
    if (followers > 0) return;
    stopLevels?.();
    stopLevels = null;
  };
}
