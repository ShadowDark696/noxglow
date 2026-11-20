export type MediaSource = HTMLImageElement | HTMLVideoElement | HTMLCanvasElement;

const SCRIM = "rgba(0, 0, 0, 0.32)";

function sourceSize(source: MediaSource): [number, number] {
  if (source instanceof HTMLVideoElement) return [source.videoWidth, source.videoHeight];
  if (source instanceof HTMLImageElement) return [source.naturalWidth, source.naturalHeight];
  return [source.width, source.height];
}

export class MediaSurface {
  readonly canvas = document.createElement("canvas");
  private context: CanvasRenderingContext2D;

  constructor() {
    const context = this.canvas.getContext("2d");
    if (!context) throw new Error("2d context unavailable");
    this.context = context;
  }

  resize(width: number, height: number): void {
    this.canvas.width = Math.max(2, Math.round(width));
    this.canvas.height = Math.max(2, Math.round(height));
  }

  draw(source: MediaSource | null, blurPixels = 0): void {
    const { width, height } = this.canvas;
    if (!source) return;
    const [sourceWidth, sourceHeight] = sourceSize(source);
    if (sourceWidth === 0 || sourceHeight === 0) return;
    const zoom = blurPixels > 0 ? 1.7 : 1;
    const scale = Math.max(width / sourceWidth, height / sourceHeight) * zoom;
    const drawWidth = sourceWidth * scale;
    const drawHeight = sourceHeight * scale;
    this.context.filter = blurPixels > 0 ? `blur(${blurPixels}px) saturate(1.25) brightness(0.6)` : "none";
    this.context.drawImage(source, (width - drawWidth) / 2, (height - drawHeight) / 2, drawWidth, drawHeight);
    this.context.filter = "none";
    this.context.fillStyle = SCRIM;
    this.context.fillRect(0, 0, width, height);
  }
}
