import type { BeatFrame } from "@shared/contract";
import { beat } from "@/lib/stores/beat";

export function createDemoBeat(): () => BeatFrame {
  const demo: BeatFrame = { energy: 0, bass: 0, mid: 0, high: 0, onset: false, bpm: 120 };
  let lastKick = -1;
  return () => {
    if (beat.energy > 0.02) return beat;
    const time = performance.now() / 1000;
    const kick = (1 - ((time * 2) % 1)) ** 3;
    demo.bass = 0.12 + kick * 0.5;
    demo.mid = 0.05 + 0.04 * Math.abs(Math.sin(time * 2.6));
    demo.high = 0.02 + 0.02 * Math.abs(Math.sin(time * 4.3));
    demo.energy = 0.3 + kick * 0.3;
    const index = Math.floor(time * 2);
    demo.onset = index !== lastKick;
    lastKick = index;
    return demo;
  };
}
