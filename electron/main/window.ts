// Window: the one main window, built with the frame the settings pick, hidden into the tray and brought back from there
// or by a second start.

import { join } from "node:path";
import { app, BrowserWindow } from "electron";
import type { Events } from "../../shared/contract";
import type { Frame, Look } from "../../shared/types";
import * as settings from "../core/settings";
import { configDir } from "./config";
import { addTextMenu, lockPage, PAGE } from "./page";

// ── Types ─────────────────────────────────
/** How the window first shows; `hidden` leaves only the tray icon. */
export type Shown = "normal" | "minimized" | "hidden";

// ── State ─────────────────────────────────
let main: BrowserWindow | null = null;
let quitting = false;

// ── Private helpers ───────────────────────
function frameOptions(frame: Frame): Electron.BrowserWindowConstructorOptions {
  if (frame === "custom") return { frame: false };
  // The window buttons sit in the middle of the header's height, over its left end.
  if (frame === "overlay") return { titleBarStyle: "hidden", trafficLightPosition: { x: 16, y: 17 } };
  return { autoHideMenuBar: true };
}

// ── Public API ────────────────────────────
/** The frame for this system: its own when the look asks for it, else overlay on macOS and custom elsewhere. */
export function frameFor(look: Look, platform = process.platform): Frame {
  if (look.nativeFrame) return "native";
  return platform === "darwin" ? "overlay" : "custom";
}

/** Whether closing the window hides it instead of quitting. */
export function closesToTray(): boolean {
  return settings.load(configDir()).preferences.closeToTray;
}

/** Opens the main window with `frame`. */
export function openWindow(frame: Frame, shown: Shown): void {
  const window = new BrowserWindow({
    title: "Workstation",
    width: 1200,
    height: 780,
    minWidth: 820,
    minHeight: 560,
    center: true,
    show: false,
    // A window that starts in the tray would otherwise count as visible, and keep drawing the page.
    paintWhenInitiallyHidden: shown === "normal",
    // iro-ui's clean background, so the window doesn't flash before the page draws.
    backgroundColor: "#ffffff",
    ...frameOptions(frame),
    webPreferences: { preload: join(import.meta.dirname, "../preload/index.cjs") },
  });
  main = window;
  lockPage(window.webContents);
  addTextMenu(window.webContents);

  if (shown === "normal") window.once("ready-to-show", () => window.show());
  if (shown === "minimized") window.minimize();
  for (const event of ["maximize", "unmaximize"] as const)
    window.on(event as "maximize", () => tell("maximized-changed", window.isMaximized()));
  window.on("close", (event) => {
    // Read each time, so a change in Settings applies at once.
    if (quitting || !closesToTray()) return;
    event.preventDefault();
    window.hide();
  });
  window.on("closed", () => {
    main = null;
  });
  void window.loadURL(PAGE);
}

/** The main window while it exists. */
export function mainWindow(): BrowserWindow | null {
  return main;
}

/** Shows the main window in front: restored, unminimized and focused. */
export function bringForward(): void {
  if (main?.isMinimized()) main.restore();
  main?.show();
  main?.focus();
}

/** Lets the window close for good from now on: the app is quitting. */
export function allowClose(): void {
  quitting = true;
}

/** Quits the app, whatever "Close to tray" says. */
export function quit(): void {
  allowClose();
  app.quit();
}

/** Reports `event` to the window. */
export function tell<K extends keyof Events>(event: K, payload: Events[K]): void {
  main?.webContents.send(event, payload);
}
