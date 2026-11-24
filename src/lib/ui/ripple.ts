export function ripple(node: HTMLElement) {
  function spawn(event: PointerEvent): void {
    if (event.button !== 0) return;
    const box = node.getBoundingClientRect();
    const drop = document.createElement("span");
    drop.className = "nx-ripple";
    drop.style.left = `${event.clientX - box.left}px`;
    drop.style.top = `${event.clientY - box.top}px`;
    drop.style.setProperty("--ripple-size", `${Math.max(box.width, box.height) * 2.2}px`);
    node.appendChild(drop);
    drop.addEventListener("animationend", () => drop.remove(), { once: true });
  }

  node.addEventListener("pointerdown", spawn);
  return {
    destroy() {
      node.removeEventListener("pointerdown", spawn);
    },
  };
}
