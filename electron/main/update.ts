// Update: the app's own updates from its GitHub releases, through electron-updater. It checks after the start and every 6
// hours while "Check for updates" is on, and when the user asks; an update counts only once its signature checks out
// (`core/release.ts`), and installing runs only on the user's click. Each change reaches the window as `update-changed`.
// These are the app's only network calls besides git's own during a pull.

import { app, net, shell } from "electron";
import electronUpdater, { type UpdateInfo } from "electron-updater";
import type { UpdateStatus } from "../../shared/types";
import { codeOf, messageOf } from "../core/files";
import { checkRelease } from "../core/release";
import * as settings from "../core/settings";
import { configDir, installed } from "./config";
import { allowClose, tell } from "./window";

// ── Constants ─────────────────────────────
const RELEASES = "https://github.com/nyaridev/workstation/releases";
/** The first check waits for the window to settle. */
const FIRST_MS = 10_000;
const EVERY_MS = 6 * 60 * 60 * 1000;

// ── State ─────────────────────────────────
let now: UpdateStatus = {
  current: app.getVersion(),
  latest: null,
  step: null,
  progress: null,
  error: null,
  canUpdate: installed,
  // macOS replaces only apps signed with an Apple certificate, which this one doesn't have.
  byHand: process.platform === "darwin",
  checkedAt: null,
};

// ── Private helpers ───────────────────────
function change(edit: Partial<UpdateStatus>): UpdateStatus {
  now = { ...now, ...edit };
  tell("update-changed", now);
  return now;
}

// The updater's errors hold whole responses; the first line says it.
function reasonOf(error: unknown): string {
  if (codeOf(error) === "ERR_CHECKSUM_MISMATCH") return "the download isn't the installer that was signed";
  return messageOf(error).split("\n")[0]?.slice(0, 200) ?? "";
}

function updater() {
  const { autoUpdater } = electronUpdater;
  autoUpdater.autoDownload = false;
  autoUpdater.autoInstallOnAppQuit = false;
  autoUpdater.logger = null;
  return autoUpdater;
}

async function read(url: string): Promise<string> {
  const answer = await net.fetch(url);
  if (!answer.ok) throw new Error(`GitHub answered ${answer.status}`);
  return answer.text();
}

async function checkSignature(info: UpdateInfo): Promise<void> {
  const file = `${RELEASES}/download/v${encodeURIComponent(info.version)}/release.json`;
  try {
    const [body, signature] = await Promise.all([read(file), read(`${file}.sig`)]);
    checkRelease(body, signature, info);
  } catch (error) {
    throw new Error(`Workstation ${info.version} is out, but it can't be trusted: ${reasonOf(error)}`);
  }
}

// ── Public API ────────────────────────────
/** What the updater knows now. */
export const status = () => now;

/** Looks for a newer release, unless this build can't update or the updater is busy. */
export async function check(): Promise<UpdateStatus> {
  if (!now.canUpdate || now.step) return now;
  change({ step: "checking", error: null });
  try {
    const found = await updater().checkForUpdates();
    if (found?.isUpdateAvailable) await checkSignature(found.updateInfo);
    const latest = found?.isUpdateAvailable ? found.updateInfo.version : null;
    return change({ step: null, checkedAt: Math.floor(Date.now() / 1000), latest });
  } catch (error) {
    return change({ step: null, latest: null, error: `Couldn't check for updates: ${reasonOf(error)}` });
  }
}

/** Downloads the update a check found, installs it and starts the new version; opens its page when this system can't
 *  replace the app. electron-updater refuses a download that isn't the file whose hash the signature covered. */
export async function install(): Promise<void> {
  if (!now.latest || now.step) throw new Error("Check for updates first.");
  if (now.byHand) return shell.openExternal(`${RELEASES}/latest`);
  const running = updater();
  const report = ({ percent }: { percent: number }) => {
    const progress = Math.floor(percent) / 100;
    if (progress !== now.progress) change({ progress });
  };
  running.on("download-progress", report);
  change({ step: "downloading", progress: 0, error: null });
  try {
    await running.downloadUpdate();
    change({ step: "installing", progress: null });
    allowClose();
    running.quitAndInstall(true, true);
  } catch (error) {
    const message = `Couldn't update: ${reasonOf(error)}`;
    change({ step: null, progress: null, error: message });
    throw new Error(message);
  } finally {
    running.off("download-progress", report);
  }
}

/** Checks after the start and every 6 hours while "Check for updates" is on. */
export function startChecks(): void {
  if (!now.canUpdate) return;
  const checkIfOn = () => {
    if (settings.load(configDir()).preferences.checkForUpdates) void check();
  };
  setTimeout(checkIfOn, FIRST_MS);
  setInterval(checkIfOn, EVERY_MS);
}
