// Config: where the app keeps its settings and the workstation list, and whether this is an installed build.

import { join } from "node:path";
import { app } from "electron";

/** The app's id, which also names its config folder. The Tauri versions used the same one, so their settings carry over. */
const ID = "com.nyaridev.workstation";

/** An installed build; false in a development run, which never updates or touches what starts with the system. */
export const installed = app.isPackaged;

/** Points Electron at the app's config folder; Chromium's own files go in a folder inside it. Runs before anything
 *  reads a path. `--user-data-dir` picks another folder, for tests. */
export function choosePaths(): void {
  app.setAppUserModelId(ID);
  if (!app.commandLine.hasSwitch("user-data-dir")) app.setPath("userData", join(app.getPath("appData"), ID));
  app.setPath("sessionData", join(configDir(), "browser"));
}

/** The folder with `settings.json` and `workstations.json`. */
export function configDir(): string {
  return app.getPath("userData");
}
