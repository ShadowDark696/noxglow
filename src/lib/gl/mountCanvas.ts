export function mountCanvas(host: HTMLElement, canvas: HTMLCanvasElement) {
  host.appendChild(canvas);
  return {
    update(next: HTMLCanvasElement) {
      if (next === canvas) return;
      canvas.remove();
      canvas = next;
      host.appendChild(canvas);
    },
    destroy() {
      canvas.remove();
    },
  };
}
