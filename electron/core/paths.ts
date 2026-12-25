// Paths: comparisons and link checks at workstation boundaries. Everything that takes a path from outside goes through
// here, so nothing reads or writes past the workstation or through a link.

import { lstatSync, statSync } from "node:fs";
import { join } from "node:path";

// ── Public API ────────────────────────────
/** True for a plain file or folder, or nothing at all; false for links, Windows junctions included. */
export function plain(path: string): boolean {
  const stat = lstatSync(path, { throwIfNoEntry: false });
  return !stat || (!stat.isSymbolicLink() && (stat.isDirectory() || stat.isFile()));
}

/** The names in a relative path, or null when it could leave its root (`..`, a drive, a leading slash). */
export function partsOf(relative: string, platform = process.platform): string[] | null {
  const path = platform === "win32" ? relative.replaceAll("\\", "/") : relative;
  if (path.startsWith("/")) return null;
  const parts = path.split("/").filter(Boolean);
  const leaves = parts.some((part) => part === "." || part === ".." || (platform === "win32" && part.includes(":")));
  return leaves ? null : parts;
}

/** Whether `relative` stays inside `root` with no link on the way, the root itself included. */
export function safe(root: string, relative: string): boolean {
  const parts = partsOf(relative);
  if (!parts || !plain(root)) return false;
  let path = root;
  return parts.every((part) => {
    path = join(path, part);
    return plain(path);
  });
}

/** The absolute folder at `relative` in a workstation, refusing paths that leave it, go through a link or aren't
 *  folders. */
export function folderOf(root: string, relative: string): string {
  const full = join(root, relative);
  if (!safe(root, relative) || !statSync(full, { throwIfNoEntry: false })?.isDirectory())
    throw new Error(`${relative} isn't a folder in this workstation.`);
  return full;
}

/** A path as each system compares it: case is ignored on Windows and macOS, `\` and `/` are alike on Windows only, and
 *  a trailing separator never counts. */
export function compareForm(path: string, platform = process.platform): string {
  if (platform === "win32") return path.replaceAll("/", "\\").replace(/\\+$/, "").toLowerCase();
  const form = path.replace(/\/+$/, "");
  return platform === "darwin" ? form.toLowerCase() : form;
}

/** Whether two paths name the same place on this system. */
export function samePath(a: string, b: string): boolean {
  return compareForm(a) === compareForm(b);
}
