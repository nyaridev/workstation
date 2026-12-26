// Edited worker: finds the newest change time in each folder it takes from the shared list, in a thread of its own.
// Reading a file's time one after another is several times faster here than through Node's async calls, and the window
// never waits for it. It's built as its own file, so it imports only what Node has.

import { type Dirent, lstatSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { parentPort, workerData } from "node:worker_threads";

// ── Types ─────────────────────────────────
/** What each worker gets: every folder, and the shared place in that list. */
export interface EditedJob {
  folders: string[];
  next: SharedArrayBuffer;
}

/** What it answers: the folder's place in the list and its newest change, in Unix seconds. */
export type EditedAnswer = [index: number, seconds: number][];

// ── Constants ─────────────────────────────
/** Folders of dependencies, builds and caches: what changes there isn't the user's editing. */
const SKIP = new Set([
  ".git",
  "node_modules",
  "target",
  "dist",
  "build",
  "out",
  ".venv",
  "venv",
  "__pycache__",
  ".godot",
  ".import",
  "Library",
  "Temp",
  "obj",
  ".next",
  ".cache",
]);
/** The most files and folders looked at in one project, so a huge one stays quick. */
const MAX_ENTRIES = 20_000;

// ── Private helpers ───────────────────────
function entriesOf(folder: string): Dirent[] {
  try {
    return readdirSync(folder, { withFileTypes: true });
  } catch {
    return [];
  }
}

// The newest change time under `dir`, or null without files. Links (and Windows junctions) aren't followed.
// shortcut: stops after MAX_ENTRIES entries, so a giant project may miss a newer file; walk more if that shows.
function newest(dir: string): number | null {
  const folders = [dir];
  let seen = 0;
  let latest: number | null = null;
  for (let folder = folders.pop(); folder !== undefined; folder = folders.pop()) {
    for (const entry of entriesOf(folder)) {
      seen += 1;
      if (seen > MAX_ENTRIES) return latest;
      const path = join(folder, entry.name);
      if (entry.isDirectory() && !SKIP.has(entry.name)) folders.push(path);
      const stat = entry.isFile() ? lstatSync(path, { throwIfNoEntry: false }) : undefined;
      if (stat) latest = Math.max(latest ?? 0, Math.floor(stat.mtimeMs / 1000));
    }
  }
  return latest;
}

// ── Work ──────────────────────────────────
// Electron reads an `.asar` file as a folder and keeps it open, so a look at another app's build would block its next one.
Object.assign(process, { noAsar: true });
const { folders, next } = workerData as EditedJob;
const place = new Int32Array(next);
const found: EditedAnswer = [];
for (let i = Atomics.add(place, 0, 1); i < folders.length; i = Atomics.add(place, 0, 1)) {
  const seconds = newest(folders[i] as string);
  if (seconds !== null) found.push([i, seconds]);
}
parentPort?.postMessage(found);
