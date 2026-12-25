// Edited: when each project was last edited, as the newest change time of any file in its folder. Read only for "Sort by
// last edited", never during the scan, by a few worker threads (`edited-worker.ts`).

import { Worker } from "node:worker_threads";
import { folderOf } from "../paths";
import type { EditedAnswer, EditedJob } from "./edited-worker";

// ── Constants ─────────────────────────────
/** How many threads read. More barely helps: they wait on the same disk. */
const THREADS = 4;

// ── Private helpers ───────────────────────
function answerOf(worker: Worker): Promise<EditedAnswer> {
  return new Promise((resolve, reject) => {
    worker.once("message", resolve);
    worker.once("error", reject);
  });
}

// ── Public API ────────────────────────────
/** When each of these projects (paths from the workstation root) was last edited, in Unix seconds. Paths that aren't
 *  folders in the workstation, and empty folders, are left out. `workerFile` is `edited-worker` as built. */
export async function lastEdited(root: string, paths: string[], workerFile: string): Promise<Record<string, number>> {
  const inside = paths.flatMap((path) => {
    try {
      return [{ path, folder: folderOf(root, path) }];
    } catch {
      return [];
    }
  });
  const job: EditedJob = { folders: inside.map(({ folder }) => folder), next: new SharedArrayBuffer(4) };
  const threads = Array.from({ length: Math.min(THREADS, inside.length) }, () =>
    answerOf(new Worker(workerFile, { workerData: job })),
  );
  const found = (await Promise.all(threads)).flat();
  return Object.fromEntries(found.map(([i, seconds]) => [inside[i]?.path, seconds]));
}
