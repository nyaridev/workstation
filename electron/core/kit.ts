// Kit: the starter workstation that ships with the app, and setting one up in a folder. Files are stored under neutral
// names so they don't act on this repo (`.agents` as `dot-agents`, `AGENTS.md` as `AGENTS.kit.md`); setup writes them
// under their real names and never overwrites a file that exists. `setup-kit.ps1` does the same without the app.

import { constants, copyFileSync, existsSync, mkdirSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { codeOf, messageOf } from "./files";
import { safe } from "./paths";
import { isWorkstation } from "./workstations";

// ── Types ─────────────────────────────────
/** Where the app keeps the kit: its folder, and the `.workstation` format, which lives once, in the app's docs. */
export interface KitSource {
  kit: string;
  format: string;
}

// ── Private helpers ───────────────────────
/** The real name of a stored kit path: `dot-agents/rules` → `.agents/rules`, `AGENTS.kit.md` → `AGENTS.md`. */
export function realName(stored: string): string {
  return stored
    .split("/")
    .map((part) => (part === "AGENTS.kit.md" ? "AGENTS.md" : part.replace(/^dot-/, ".")))
    .join("/");
}

/** Every file of the kit, by its real path in a workstation. */
export function kitFiles({ kit, format }: KitSource): { path: string; source: string }[] {
  const stored = readdirSync(kit, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name));
  const files = stored.map((source) => ({
    path: realName(relative(kit, source).replaceAll("\\", "/")),
    source,
  }));
  return [...files, { path: "_meta/docs/workstation-file.md", source: format }];
}

// ── Public API ────────────────────────────
/** Writes the starter workstation into `root` (an existing folder), skipping every file that's already there. Returns
 *  the paths it wrote and the ones it left alone. */
export function setup(root: string, from: KitSource): { written: string[]; skipped: string[] } {
  if (!statSync(root, { throwIfNoEntry: false })?.isDirectory()) throw new Error(`${root} isn't a folder.`);
  if (existsSync(join(root, ".workstation")) && !isWorkstation(root))
    throw new Error("This folder has a project record or an invalid workstation marker. Choose another folder.");
  const files = kitFiles(from);
  const linked = files.find(({ path }) => !safe(root, path));
  if (linked) throw new Error(`Choose a plain destination without links: ${linked.path}`);

  const report = { written: [] as string[], skipped: [] as string[] };
  for (const { path, source } of files) {
    const target = join(root, path);
    try {
      mkdirSync(dirname(target), { recursive: true });
      // Fails when the file exists, even one made since the check, so nothing is ever overwritten.
      copyFileSync(source, target, constants.COPYFILE_EXCL);
      report.written.push(path);
    } catch (error) {
      if (codeOf(error) !== "EEXIST") throw new Error(`Can't write ${path}: ${messageOf(error)}`);
      report.skipped.push(path);
    }
  }
  return report;
}
