const JUMP_MS = 1200;
const SOFT_MS = 180;
const BLEND_MS = 1400;

export interface LyricClock {
  baseMs: number;
  basePerf: number;
  running: boolean;
  emitMs: number;
  lastCommitSample: number;
  lastBlendPerf: number;
  hardSyncMs: number;
  durationMs: number;
}

export function createClock(): LyricClock {
  return {
    baseMs: 0,
    basePerf: 0,
    running: false,
    emitMs: 0,
    lastCommitSample: -1,
    lastBlendPerf: 0,
    hardSyncMs: -1,
    durationMs: 0,
  };
}

export function resetClock(clock: LyricClock): void {
  Object.assign(clock, createClock());
}

export function hardSync(clock: LyricClock, ms: number): void {
  clock.hardSyncMs = Math.max(0, ms);
}

function stepRaw(clock: LyricClock, sample: number, paused: boolean, now: number): number {
  const hasSample = Number.isFinite(sample) && sample >= 0;
  if (paused) {
    const ms = hasSample ? sample : Math.max(0, clock.emitMs);
    clock.baseMs = ms;
    clock.basePerf = now;
    clock.running = false;
    clock.emitMs = ms;
    clock.lastBlendPerf = now;
    if (hasSample) clock.lastCommitSample = sample;
    return ms;
  }
  if (!clock.running) {
    clock.baseMs = hasSample ? sample : clock.baseMs;
    clock.basePerf = now;
    clock.running = true;
    clock.lastBlendPerf = now;
    if (hasSample) clock.lastCommitSample = sample;
    clock.emitMs = clock.baseMs;
    return clock.emitMs;
  }
  if (clock.hardSyncMs >= 0) {
    const target = clock.hardSyncMs;
    clock.baseMs = target;
    clock.basePerf = now;
    clock.lastCommitSample = target;
    clock.hardSyncMs = -1;
    clock.lastBlendPerf = now;
    clock.emitMs = target;
    return target;
  }
  let free = clock.baseMs + (now - clock.basePerf);
  if (hasSample) {
    const drift = sample - free;
    const jumped =
      Math.abs(drift) > JUMP_MS ||
      (clock.lastCommitSample >= 0 && Math.abs(sample - clock.lastCommitSample) >= JUMP_MS);
    if (jumped) {
      free = sample;
      clock.baseMs = sample;
      clock.basePerf = now;
    } else if (Math.abs(drift) > SOFT_MS) {
      const since = Math.min(120, Math.max(0, now - clock.lastBlendPerf));
      clock.baseMs += drift * Math.min(1, since / BLEND_MS);
      free = clock.baseMs + (now - clock.basePerf);
    }
    clock.lastCommitSample = sample;
  }
  clock.lastBlendPerf = now;
  if (clock.durationMs > 0) free = Math.min(free, clock.durationMs);
  clock.emitMs = free;
  return free;
}

export function stepClock(clock: LyricClock, sample: number, paused: boolean, now: number): number {
  const previous = clock.emitMs;
  const pendingJump = clock.hardSyncMs >= 0;
  let value = stepRaw(clock, sample, paused, now);
  const isSmallStepBack = !Number.isFinite(sample) || Math.abs(sample - previous) < JUMP_MS;
  if (!paused && !pendingJump && value < previous && isSmallStepBack) {
    value = previous;
    clock.emitMs = previous;
  }
  return value;
}
