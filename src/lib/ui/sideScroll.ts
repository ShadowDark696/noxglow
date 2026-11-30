const DRAG_THRESHOLD = 6;

export function sideScroll(node: HTMLElement) {
  let startX = 0;
  let startLeft = 0;
  let pointer: number | null = null;
  let isDragging = false;

  const canMove = (delta: number) =>
    delta < 0 ? node.scrollLeft > 0 : node.scrollLeft + node.clientWidth < node.scrollWidth - 1;

  const wheel = (event: WheelEvent) => {
    if (event.ctrlKey || Math.abs(event.deltaX) > Math.abs(event.deltaY)) return;
    if (!canMove(event.deltaY)) return;
    event.preventDefault();
    node.scrollLeft += event.deltaY;
  };

  const down = (event: PointerEvent) => {
    if (event.button !== 0 || event.pointerType === "touch") return;
    pointer = event.pointerId;
    startX = event.clientX;
    startLeft = node.scrollLeft;
    isDragging = false;
  };

  const move = (event: PointerEvent) => {
    if (pointer !== event.pointerId) return;
    const distance = event.clientX - startX;
    if (!isDragging && Math.abs(distance) < DRAG_THRESHOLD) return;
    if (!isDragging) {
      isDragging = true;
      node.setPointerCapture(event.pointerId);
      node.style.cursor = "grabbing";
    }
    node.scrollLeft = startLeft - distance;
  };

  const up = (event: PointerEvent) => {
    if (pointer !== event.pointerId) return;
    pointer = null;
    node.style.cursor = "";
    if (node.hasPointerCapture(event.pointerId)) node.releasePointerCapture(event.pointerId);
  };

  const swallow = (event: MouseEvent) => {
    if (!isDragging) return;
    isDragging = false;
    event.preventDefault();
    event.stopPropagation();
  };

  const noDrag = (event: DragEvent) => event.preventDefault();

  node.addEventListener("wheel", wheel, { passive: false });
  node.addEventListener("dragstart", noDrag);
  node.addEventListener("pointerdown", down);
  node.addEventListener("pointermove", move);
  node.addEventListener("pointerup", up);
  node.addEventListener("pointercancel", up);
  node.addEventListener("click", swallow, true);
  return {
    destroy() {
      node.removeEventListener("wheel", wheel);
      node.removeEventListener("dragstart", noDrag);
      node.removeEventListener("pointerdown", down);
      node.removeEventListener("pointermove", move);
      node.removeEventListener("pointerup", up);
      node.removeEventListener("pointercancel", up);
      node.removeEventListener("click", swallow, true);
    },
  };
}
