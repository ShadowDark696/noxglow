import type { BeatFrame } from "@shared/contract";
import { listen } from "@/lib/ipc/client";

export const beat: BeatFrame = { energy: 0, bass: 0, mid: 0, high: 0, onset: false, bpm: null };

export function startBeat() {
  return listen("beat", (payload) => Object.assign(beat, payload));
}
