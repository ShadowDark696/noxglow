export type Stage = "prepare" | "copy" | "shortcuts" | "finish";

export type Command =
  "drag" | "minimize" | "close" | "install" | "install-no-shortcut" | "launch" | "classic";

export type SetupMessage =
  { kind: "progress"; value: number; stage: Stage } | { kind: "done" } | { kind: "failed"; reason: string };

export interface SetupInfo {
  version: string;
  path: string;
  bytes: number;
  installed: boolean;
  auto: boolean;
}

declare global {
  interface Window {
    ipc?: { postMessage(message: string): void };
    noxSetup?: (message: SetupMessage) => void;
    noxSetupInfo?: SetupInfo;
  }
}

export const info: SetupInfo = window.noxSetupInfo ?? {
  version: "dev",
  path: "%LOCALAPPDATA%\\Noxglow",
  bytes: 36_000_000,
  installed: false,
  auto: false,
};

function rehearse(): void {
  const started = performance.now();
  const timer = setInterval(() => {
    const share = Math.min(1, (performance.now() - started) / 6000);
    const value = Math.min(0.97, share);
    const stage: Stage =
      value < 0.08 ? "prepare" : value < 0.8 ? "copy" : value < 0.95 ? "shortcuts" : "finish";
    window.noxSetup?.({ kind: "progress", value, stage });
    if (share >= 1) {
      clearInterval(timer);
      window.noxSetup?.({ kind: "done" });
    }
  }, 120);
}

export function send(command: Command): void {
  if (window.ipc) {
    window.ipc.postMessage(command);
    return;
  }
  if (command === "install" || command === "install-no-shortcut") rehearse();
}

export function listen(handler: (message: SetupMessage) => void): void {
  window.noxSetup = handler;
}
