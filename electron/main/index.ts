// Main: starts the app. Only wires things up; each part is its own module.

import { app, Menu } from "electron";
import * as settings from "../core/settings";
import { answerCommands } from "./commands";
import { choosePaths, configDir, installed } from "./config";
import { registerScheme, servePage } from "./page";
import { restoreStart, startedAtSignIn } from "./start";
import { addTray } from "./tray";
import { startChecks } from "./update";
import { allowClose, applyTheme, bringForward, closesToTray, frameFor, openWindow } from "./window";

choosePaths();
registerScheme();

// One copy at a time: a second start hands over to the running app and ends here.
if (app.requestSingleInstanceLock()) void start();
else {
  if (!installed) console.log("Workstation is already running: quit it from its tray icon first.");
  app.exit(0);
}

async function start(): Promise<void> {
  app.on("second-instance", bringForward);
  app.on("activate", bringForward);
  app.on("before-quit", allowClose);
  app.on("window-all-closed", () => app.quit());

  await app.whenReady();
  // macOS copies and pastes through its menu. Elsewhere there's none, and an installed app has no reload or dev tools.
  if (process.platform === "darwin")
    Menu.setApplicationMenu(
      Menu.buildFromTemplate([{ role: "appMenu" }, { role: "editMenu" }, { role: "windowMenu" }]),
    );
  else if (installed) Menu.setApplicationMenu(null);

  restoreStart();
  // The window keeps this frame until the next start, whatever Settings says meanwhile.
  const { look } = settings.load(configDir());
  const frame = frameFor(look);
  applyTheme(look.theme);
  servePage();
  answerCommands(frame);
  addTray();
  openWindow(frame, !startedAtSignIn() ? "normal" : closesToTray() ? "hidden" : "minimized");
  startChecks();
}
