// Start: opening Workstation, minimized, when the user signs in. The preference wins: saving it turns the system's entry
// on or off, and an installed build puts back an entry an upgrade removed. A development run leaves the system alone, so
// the entry never points at it.

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { app } from "electron";
import { messageOf } from "../core/files";
import * as settings from "../core/settings";
import { autostartFile, MINIMIZED, planStart, takeInstallerChoice } from "../core/start";
import { configDir, installed } from "./config";

// ── Private helpers ───────────────────────
// Electron has no start entry on Linux: it's a file there. An AppImage starts from its own file, not the one unpacked.
function setLinuxEntry(on: boolean): void {
  const file = join(app.getPath("appData"), "autostart/workstation.desktop");
  mkdirSync(dirname(file), { recursive: true });
  if (on) writeFileSync(file, autostartFile(process.env.APPIMAGE ?? process.execPath));
  else rmSync(file, { force: true });
}

// ── Public API ────────────────────────────
/** Whether the system started this run at sign-in. */
export function startedAtSignIn(): boolean {
  return process.argv.includes(MINIMIZED) || app.getLoginItemSettings().wasOpenedAtLogin === true;
}

/** Makes the system's start entry match `on`. */
export function syncStart(on: boolean): void {
  if (!installed) return;
  try {
    if (process.platform === "linux") setLinuxEntry(on);
    // The name is the one the Tauri versions used on Windows, so their entry is replaced, not doubled.
    else app.setLoginItemSettings({ openAtLogin: on, args: [MINIMIZED], name: "Workstation" });
  } catch (error) {
    const what = process.platform === "win32" ? "start with Windows" : "open at login";
    throw new Error(`Couldn't change ${what}: ${messageOf(error)}`);
  }
}

/** At start: takes the installer's choice into the preference when there is one, and makes the entry match; otherwise
 *  puts back an entry the preference wants. */
export function restoreStart(): void {
  if (!installed) return;
  const { preferences } = settings.load(configDir());
  const plan = planStart(preferences.startWithSystem, takeInstallerChoice(configDir()));
  try {
    if (plan.save) settings.setPreferences(configDir(), { ...preferences, startWithSystem: plan.on });
    if (plan.sync) syncStart(plan.on);
  } catch {
    // The app works without its start entry; Settings shows the error when the user changes it.
  }
}
