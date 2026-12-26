// Reads worker: runs the reads that take a while in a thread of its own. Starting a program or a thread blocks whoever
// does it, and the main thread also moves the window: a list of repos would make dragging it stutter.

import { parentPort } from "node:worker_threads";
import { messageOf } from "./files";
import { commits, diffs, overview, statuses } from "./git";
import { lastEdited, scan } from "./scan";

// ── Types ─────────────────────────────────
export type Reads = typeof READS;
/** What the main thread asks. */
export interface ReadAsk {
  id: number;
  name: keyof Reads;
  args: unknown[];
}
/** What it gets back, in any order. */
export type ReadAnswer = { id: number; value: unknown } | { id: number; error: string };

// ── Work ──────────────────────────────────
const READS = { scan, lastEdited, statuses, overview, diffs, commits };

async function answer({ id, name, args }: ReadAsk): Promise<ReadAnswer> {
  try {
    return { id, value: await (READS[name] as (...args: unknown[]) => unknown)(...args) };
  } catch (error) {
    return { id, error: messageOf(error) };
  }
}

parentPort?.on("message", async (ask: ReadAsk) => parentPort?.postMessage(await answer(ask)));
