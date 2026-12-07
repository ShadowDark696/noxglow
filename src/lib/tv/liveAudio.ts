const SAMPLE_RATE = 48000;
const HEADER_BYTES = 44;
const LEAD_SECONDS = 0.15;
const MAX_QUEUE_SECONDS = 0.5;
const BLOCK_BYTES = 4800 * 4;

export function playLive(url: string): () => void {
  const context = new AudioContext({ sampleRate: SAMPLE_RATE, latencyHint: "interactive" });
  const controller = new AbortController();
  let nextTime = 0;
  let leftover = new Uint8Array(0);
  let headerLeft = HEADER_BYTES;

  const schedule = (bytes: Uint8Array) => {
    const frames = Math.floor(bytes.length / 4);
    if (frames === 0) return;
    const now = context.currentTime;
    if (nextTime < now + LEAD_SECONDS / 2) nextTime = now + LEAD_SECONDS;
    if (nextTime - now > MAX_QUEUE_SECONDS) return;
    const buffer = context.createBuffer(2, frames, SAMPLE_RATE);
    const left = buffer.getChannelData(0);
    const right = buffer.getChannelData(1);
    const view = new DataView(bytes.buffer, bytes.byteOffset, frames * 4);
    for (let frame = 0; frame < frames; frame += 1) {
      left[frame] = view.getInt16(frame * 4, true) / 32768;
      right[frame] = view.getInt16(frame * 4 + 2, true) / 32768;
    }
    const source = context.createBufferSource();
    source.buffer = buffer;
    source.connect(context.destination);
    source.start(nextTime);
    nextTime += buffer.duration;
  };

  const consume = (chunk: Uint8Array) => {
    let data = chunk;
    if (headerLeft > 0) {
      const skip = Math.min(headerLeft, data.length);
      headerLeft -= skip;
      data = data.subarray(skip);
    }
    const joined = new Uint8Array(leftover.length + data.length);
    joined.set(leftover);
    joined.set(data, leftover.length);
    if (joined.length < BLOCK_BYTES) {
      leftover = joined;
      return;
    }
    const usable = joined.length - (joined.length % 4);
    schedule(joined.subarray(0, usable));
    leftover = joined.slice(usable);
  };

  const run = async () => {
    while (!controller.signal.aborted) {
      headerLeft = HEADER_BYTES;
      leftover = new Uint8Array(0);
      try {
        const response = await fetch(url, { signal: controller.signal, cache: "no-store" });
        const reader = response.body?.getReader();
        if (!reader) throw new Error("no body");
        for (;;) {
          if (context.state === "suspended") void context.resume();
          const { done, value } = await reader.read();
          if (done) break;
          consume(value);
        }
      } catch {
        if (controller.signal.aborted) return;
      }
      await new Promise((resolve) => setTimeout(resolve, 2000));
    }
  };

  void run();
  return () => {
    controller.abort();
    void context.close();
  };
}
