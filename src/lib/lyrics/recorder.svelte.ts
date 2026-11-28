import { invoke } from "@tauri-apps/api/core";

export const recording = $state({ isActive: false, missingFfmpeg: 0 });

let recorder: MediaRecorder | null = null;

const RATE = 48000;
const BLOCK = 2048;
const MAX_QUEUE = BLOCK * 2 * 3;
const WARMUP_FRAMES = 90;
const WARMUP_MAX_MS = 3000;

async function warmUp(stream: MediaStream): Promise<void> {
  const video = document.createElement("video");
  video.muted = true;
  video.srcObject = stream;
  await video.play().catch(() => undefined);
  await new Promise<void>((resolve) => {
    let frames = 0;
    const deadline = setTimeout(resolve, WARMUP_MAX_MS);
    const step = () => {
      frames += 1;
      if (frames >= WARMUP_FRAMES) {
        clearTimeout(deadline);
        resolve();
        return;
      }
      video.requestVideoFrameCallback(step);
    };
    video.requestVideoFrameCallback(step);
  });
  video.pause();
  video.srcObject = null;
}

function loopbackTrack(): { tracks: MediaStreamTrack[]; stop: () => void } {
  const context = new AudioContext({ sampleRate: RATE });
  const output = context.createMediaStreamDestination();
  const node = context.createScriptProcessor(BLOCK, 0, 2);
  let queue = new Float32Array(0);
  node.onaudioprocess = (event) => {
    const left = event.outputBuffer.getChannelData(0);
    const right = event.outputBuffer.getChannelData(1);
    const frames = Math.min(BLOCK, queue.length / 2);
    for (let index = 0; index < frames; index++) {
      left[index] = queue[index * 2] ?? 0;
      right[index] = queue[index * 2 + 1] ?? 0;
    }
    left.fill(0, frames);
    right.fill(0, frames);
    queue = queue.slice(frames * 2);
  };
  node.connect(output);
  void invoke("record_audio_start");
  const timer = setInterval(async () => {
    const samples = await invoke<number[]>("record_audio_drain").catch(() => []);
    if (samples.length === 0) return;
    const merged = new Float32Array(queue.length + samples.length);
    merged.set(queue);
    merged.set(samples, queue.length);
    queue = merged.length > MAX_QUEUE ? merged.slice(merged.length - BLOCK * 2) : merged;
  }, 50);
  return {
    tracks: output.stream.getAudioTracks(),
    stop: () => {
      clearInterval(timer);
      void invoke("record_audio_stop");
      node.disconnect();
      void context.close();
    },
  };
}

async function save(chunks: Blob[], mime: string): Promise<void> {
  const blob = new Blob(chunks, { type: mime });
  const extension = mime.startsWith("video/mp4") ? "mp4" : "webm";
  const stamp = new Date().toISOString().slice(0, 19).replace(/[T:]/g, "-");
  const name = `noxglow-lyrics-${stamp}.${extension}`;
  const bytes = new Uint8Array(await blob.arrayBuffer());
  await invoke("record_save", bytes, { headers: { "x-name": name } }).catch(() => {
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = name;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
  });
}

export async function toggleRecording(): Promise<void> {
  if (recorder) {
    recorder.stop();
    return;
  }
  const ready = await invoke<boolean>("record_ffmpeg_ready").catch(() => true);
  if (!ready) recording.missingFfmpeg += 1;
  const stream = await navigator.mediaDevices
    .getDisplayMedia({
      video: { frameRate: 60, displaySurface: "browser" },
      audio: false,
      preferCurrentTab: true,
      selfBrowserSurface: "include",
    } as DisplayMediaStreamOptions)
    .catch(() => null);
  if (!stream) return;
  await warmUp(stream);
  const loopback = loopbackTrack();
  const mixed = new MediaStream([...stream.getVideoTracks(), ...loopback.tracks]);
  const chunks: Blob[] = [];
  const mime =
    [
      "video/mp4;codecs=avc1.640028,mp4a.40.2",
      "video/mp4;codecs=avc1,opus",
      "video/mp4",
      "video/webm;codecs=vp9,opus",
    ].find((type) => MediaRecorder.isTypeSupported(type)) ?? "video/webm";
  const active = new MediaRecorder(mixed, { mimeType: mime, videoBitsPerSecond: 12_000_000 });
  active.ondataavailable = (event) => {
    if (event.data.size > 0) chunks.push(event.data);
  };
  active.onstop = () => {
    stream.getTracks().forEach((track) => track.stop());
    loopback.stop();
    recorder = null;
    recording.isActive = false;
    void save(chunks, mime);
  };
  stream.getVideoTracks()[0]?.addEventListener("ended", () => active.state !== "inactive" && active.stop());
  active.start(1000);
  recorder = active;
  recording.isActive = true;
}
