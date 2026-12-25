// Backend: how the window asks the main process for anything: `backend.gitPull(root, path)`, one method per command in
// `shared/contract.ts`. In a plain browser (`pnpm dev`) the answers come from `fakeBridge.ts`.

import type { Bridge, Commands, Events } from "../../shared/contract";

// ── Types ─────────────────────────────────
declare global {
  interface Window {
    /** Set by the preload; missing in a plain browser. */
    workstation?: Bridge;
  }
}

type Name = keyof Commands;
type Backend = {
  [K in Name]: (...args: Parameters<Commands[K]>) => Promise<ReturnType<Commands[K]>>;
};

// ── Private helpers ───────────────────────
async function findBridge(): Promise<Bridge> {
  if (window.workstation) return window.workstation;
  if (import.meta.env.DEV) return (await import("./fakeBridge")).fakeBridge;
  throw new Error("Workstation's window runs only inside its app.");
}
const bridge = findBridge();

async function ask<K extends Name>(name: K, args: Parameters<Commands[K]>): Promise<ReturnType<Commands[K]>> {
  const answer = await (await bridge).call(name, ...args);
  if ("error" in answer) throw answer.error;
  return answer.value;
}

// ── Public API ────────────────────────────
/** Every command, answered by the main process. A refused one rejects with its reason as text. */
export const backend = new Proxy({} as Backend, {
  get:
    (_, name) =>
    (...args: unknown[]) =>
      ask(name as Name, args as Parameters<Commands[Name]>),
});

/** Calls `handler` on every `event` the main process reports; returns a function that stops. */
export function onEvent<K extends keyof Events>(event: K, handler: (payload: Events[K]) => void): () => void {
  const listening = bridge.then((b) => b.on(event, handler));
  return () => void listening.then((stop) => stop());
}
