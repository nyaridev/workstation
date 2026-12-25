// Start: the choices around starting with the system that don't need Electron: what the installer left, what to do with
// the start entry, and Linux's entry file.

import { readFileSync, rmSync } from "node:fs";
import { join } from "node:path";

// ── Constants ─────────────────────────────
/** The argument the system starts Workstation with: open minimized. */
export const MINIMIZED = "--minimized";
/** Where the Windows installer leaves its "Start Workstation with Windows" box: `1` or `0` (`build/installer.nsh`). */
const CHOICE_FILE = "start-with-system";

// ── Types ─────────────────────────────────
/** What to do with the start entry when the app starts. */
export interface Plan {
  /** Whether the entry should be on. */
  on: boolean;
  /** The installer chose: save `on` as the preference. */
  save: boolean;
  /** Make the entry match `on`. */
  sync: boolean;
}

// ── Public API ────────────────────────────
/** The installer's choice, if an install left one since the last start: read once, then removed. */
export function takeInstallerChoice(config: string): boolean | null {
  const file = join(config, CHOICE_FILE);
  try {
    const choice = readFileSync(file, "utf8").trim();
    rmSync(file);
    return choice === "1" ? true : choice === "0" ? false : null;
  } catch {
    return null;
  }
}

/** The installer's choice wins once; otherwise an entry the preference wants is put back, and never removed. */
export function planStart(preference: boolean, installer: boolean | null): Plan {
  if (installer !== null) return { on: installer, save: true, sync: true };
  return { on: preference, save: false, sync: preference };
}

/** Linux's autostart file for the program at `path`. */
export function autostartFile(path: string): string {
  // Inside quotes, the desktop entry format escapes these four.
  const program = path.replace(/["`$\\]/g, "\\$&").replaceAll("%", "%%");
  return `[Desktop Entry]\nType=Application\nName=Workstation\nExec="${program}" ${MINIMIZED}\nTerminal=false\n`;
}
