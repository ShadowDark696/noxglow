const KEY = "noxglow-share-edge";

export const shareEdge = $state({ on: localStorage.getItem(KEY) === "1" });

addEventListener("storage", (event) => {
  if (event.key === KEY) shareEdge.on = event.newValue === "1";
});

export function setShareEdge(on: boolean): void {
  shareEdge.on = on;
  localStorage.setItem(KEY, on ? "1" : "0");
}
