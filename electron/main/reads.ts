// Reads: asks the reads worker (`core/reads-worker.ts`), so the thread that moves the window never waits for the disk or
// for git to start.

import { join } from "node:path";
import { Worker } from "node:worker_threads";
import type { ReadAnswer, ReadAsk, Reads } from "../core/reads-worker";

// ── State ─────────────────────────────────
let worker: Worker | null = null;
let lastId = 0;
const waiting = new Map<number, (answer: ReadAnswer) => void>();

// ── Private helpers ───────────────────────
function start(): Worker {
  const started = new Worker(join(import.meta.dirname, "reads-worker.js"));
  started.on("message", (answer: ReadAnswer) => {
    waiting.get(answer.id)?.(answer);
    waiting.delete(answer.id);
  });
  // A crash fails what was asked; the next read starts a new one.
  started.on("error", (error: Error) => {
    worker = null;
    for (const [id, tell] of waiting) tell({ id, error: error.message });
    waiting.clear();
  });
  return started;
}

// ── Public API ────────────────────────────
/** Runs one of the worker's reads. */
export async function read<K extends keyof Reads>(
  name: K,
  ...args: Parameters<Reads[K]>
): Promise<Awaited<ReturnType<Reads[K]>>> {
  worker ??= start();
  const ask: ReadAsk = { id: ++lastId, name, args };
  const answer = await new Promise<ReadAnswer>((resolve) => {
    waiting.set(ask.id, resolve);
    worker?.postMessage(ask);
  });
  if ("error" in answer) throw new Error(answer.error);
  return answer.value as Awaited<ReturnType<Reads[K]>>;
}
