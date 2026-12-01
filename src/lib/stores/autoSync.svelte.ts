const KEY = "noxglow-auto-voice-sync";

export const autoSync = $state({ on: localStorage.getItem(KEY) !== "0", busy: false });

addEventListener("storage", (event) => {
  if (event.key === KEY) autoSync.on = event.newValue !== "0";
});

export function setAutoSync(on: boolean): void {
  autoSync.on = on;
  localStorage.setItem(KEY, on ? "1" : "0");
}
