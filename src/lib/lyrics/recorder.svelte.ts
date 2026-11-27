export const recording = $state({ isActive: false });

let recorder: MediaRecorder | null = null;

function save(chunks: Blob[]): void {
  const blob = new Blob(chunks, { type: "video/webm" });
  const link = document.createElement("a");
  const stamp = new Date().toISOString().slice(0, 19).replace(/[T:]/g, "-");
  link.href = URL.createObjectURL(blob);
  link.download = `noxglow-lyrics-${stamp}.webm`;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}

export async function toggleRecording(): Promise<void> {
  if (recorder) {
    recorder.stop();
    return;
  }
  const stream = await navigator.mediaDevices
    .getDisplayMedia({ video: { frameRate: 60 }, audio: true })
    .catch(() => null);
  if (!stream) return;
  const chunks: Blob[] = [];
  const mime = MediaRecorder.isTypeSupported("video/webm;codecs=vp9")
    ? "video/webm;codecs=vp9"
    : "video/webm";
  const active = new MediaRecorder(stream, { mimeType: mime, videoBitsPerSecond: 12_000_000 });
  active.ondataavailable = (event) => {
    if (event.data.size > 0) chunks.push(event.data);
  };
  active.onstop = () => {
    stream.getTracks().forEach((track) => track.stop());
    recorder = null;
    recording.isActive = false;
    save(chunks);
  };
  stream.getVideoTracks()[0]?.addEventListener("ended", () => active.state !== "inactive" && active.stop());
  active.start(1000);
  recorder = active;
  recording.isActive = true;
}
