import type { CommandMap, EventMap } from "@shared/contract";

type Handler = (payload: unknown) => void;

interface Envelope {
  e: string;
  p: unknown;
}

export const tvToken = location.pathname === "/tv" ? new URLSearchParams(location.search).get("token") : null;

const handlers = new Map<string, Set<Handler>>();
const latest = new Map<string, unknown>();
let clockOffsetMs = 0;
let source: EventSource | null = null;

function withLocalClock(name: string, payload: unknown): unknown {
  if (name !== "now-playing" || !payload || typeof payload !== "object") return payload;
  const playing = payload as { updatedAt: number };
  return { ...playing, updatedAt: playing.updatedAt + clockOffsetMs };
}

function deliver(envelope: Envelope): void {
  if (envelope.e === "hello") {
    const { now } = envelope.p as { now: number };
    clockOffsetMs = Date.now() - now;
    return;
  }
  const payload = withLocalClock(envelope.e, envelope.p);
  latest.set(envelope.e, payload);
  handlers.get(envelope.e)?.forEach((handler) => handler(payload));
}

function connect(): void {
  if (source || !tvToken) return;
  source = new EventSource(`/tv/events?token=${encodeURIComponent(tvToken)}`);
  source.onmessage = (message) => deliver(JSON.parse(message.data) as Envelope);
}

export async function netListen<K extends keyof EventMap>(
  event: K,
  handler: (payload: EventMap[K]) => void,
): Promise<() => void> {
  connect();
  const wrapped: Handler = (payload) => handler(payload as EventMap[K]);
  const group = handlers.get(event) ?? new Set<Handler>();
  group.add(wrapped);
  handlers.set(event, group);
  if (latest.has(event)) queueMicrotask(() => wrapped(latest.get(event)));
  return () => group.delete(wrapped);
}

export async function netInvoke<K extends keyof CommandMap>(command: K): Promise<CommandMap[K]["result"]> {
  const response = await fetch(`/tv/invoke?token=${encodeURIComponent(tvToken ?? "")}`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ command }),
  });
  if (!response.ok) throw new Error(`${String(command)} is not available on the TV`);
  return (await response.json()) as CommandMap[K]["result"];
}
