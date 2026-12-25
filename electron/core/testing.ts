// Test support: a fresh temp folder for building a fake workstation, removed when the test ends.

import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { onTestFinished } from "vitest";

/** A temp folder with short ways to fill it; `path` is its own path. */
export function tempFolder() {
  const path = mkdtempSync(join(realpathSync.native(tmpdir()), "workstation-test-"));
  onTestFinished(() => rmSync(path, { recursive: true, force: true, maxRetries: 5 }));
  const at = (rel: string) => join(path, rel);
  return {
    path,
    at,
    /** Makes a folder and its parents, and returns its path. */
    dir(rel: string): string {
      mkdirSync(at(rel), { recursive: true });
      return at(rel);
    },
    /** Writes a file, making its folder, and returns its path. */
    file(rel: string, text: string): string {
      mkdirSync(dirname(at(rel)), { recursive: true });
      writeFileSync(at(rel), text);
      return at(rel);
    },
    read: (rel: string) => readFileSync(at(rel), "utf8"),
  };
}
