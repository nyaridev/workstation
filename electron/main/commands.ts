// Commands: answers what the window asks (`shared/contract.ts`), each with one call into the core. Nothing from the window
// is trusted: a call must come from the app's own page with arguments of the right shape, a workstation must be in the
// saved list, and a folder can only be added or set up after the user picked it.

import { join } from "node:path";
import { app, dialog, ipcMain, shell } from "electron";
import type { Answer, Commands } from "../../shared/contract";
import type { Frame, Listing } from "../../shared/types";
import { isObject, messageOf } from "../core/files";
import * as git from "../core/git";
import { setup } from "../core/kit";
import { folderOf } from "../core/paths";
import * as scan from "../core/scan";
import * as settings from "../core/settings";
import { watch } from "../core/watch";
import * as workstations from "../core/workstations";
import { configDir, installed } from "./config";
import { isOwnPage } from "./page";
import { read } from "./reads";
import { syncStart } from "./start";
import * as update from "./update";
import { applyTheme, mainWindow, tell } from "./window";

// ── Types ─────────────────────────────────
type Name = keyof Commands;
type Handler<K extends Name> = (
  ...args: Parameters<Commands[K]>
) => ReturnType<Commands[K]> | Promise<ReturnType<Commands[K]>>;
type Check = (value: unknown) => boolean;

// ── Constants ─────────────────────────────
/** The most diffs or commits one call reads (a refresh rereads every page shown). */
const PAGE_LIMIT = 500;
const SYSTEMS: Partial<Record<NodeJS.Platform, string>> = { win32: "windows", darwin: "macos" };
/** The kit and the format doc: beside the app when installed, in the repo otherwise. */
const RESOURCES = installed ? process.resourcesPath : app.getAppPath();
const KIT = { kit: join(RESOURCES, "kit"), format: join(RESOURCES, "docs/workstation-file.md") };
const EDITED_WORKER = join(import.meta.dirname, "edited-worker.js");

// ── State ─────────────────────────────────
/** The frame the window got at start; a changed setting applies at the next one. */
let frame: Frame = "native";
/** Folders the user picked in the dialog since the start. */
const picked = new Set<string>();
let stopWatching = () => {};

// ── Private helpers ───────────────────────
const listed = (root: string) => workstations.listedRoot(configDir(), root);
const inside = (root: string, path: string) => folderOf(listed(root), path);

function repoAt(root: string, path: string): string {
  const repo = git.repoDir(inside(root, path));
  if (!repo) throw new Error("This folder isn't a git repo.");
  return repo;
}

function pickedRoot(root: string): string {
  if (!picked.has(root)) throw new Error(`Pick ${root} in the folder dialog first.`);
  return root;
}

// Watches the open workstation, if it's reachable, after the list was read or changed. A watcher that can't start only
// stops live updates, so the list is returned either way.
function follow(listing: Listing): Listing {
  stopWatching();
  stopWatching = () => {};
  const open = listing.workstations.find((w) => w.available && w.root === listing.open);
  if (open) {
    try {
      stopWatching = watch(open.root, () => tell("projects-changed", open.root));
    } catch {}
  }
  return listing;
}

// ── Handlers ──────────────────────────────
const HANDLERS: { [K in Name]: Handler<K> } = {
  appInfo: () => ({ version: app.getVersion(), os: SYSTEMS[process.platform] ?? "linux", frame }),

  getSettings: () => settings.load(configDir()),
  setLook: (look) => {
    const saved = settings.setLook(configDir(), look);
    applyTheme(saved.look.theme);
    return saved;
  },
  setPreferences: (preferences) => {
    // First, so a start entry the system refuses leaves the setting as it was.
    syncStart(preferences.startWithSystem);
    return settings.setPreferences(configDir(), preferences);
  },
  setFilters: (root, filters) => settings.setFilters(configDir(), listed(root), filters),
  setPanelWidth: (panel, width) => settings.setPanelWidth(configDir(), panel, width),

  pickFolder: async () => {
    const window = mainWindow();
    const options: Electron.OpenDialogOptions = { title: "Pick a workstation folder", properties: ["openDirectory"] };
    const { filePaths } = await (window ? dialog.showOpenDialog(window, options) : dialog.showOpenDialog(options));
    const folder = filePaths[0] ?? null;
    if (folder) picked.add(folder);
    return folder;
  },
  listWorkstations: () => follow(workstations.list(configDir())),
  addWorkstation: (root) => follow(workstations.add(configDir(), pickedRoot(root))),
  setupWorkstation: (root) => {
    const { written, skipped } = setup(pickedRoot(root), KIT);
    const listing = follow(workstations.add(configDir(), root));
    return { listing, written: written.length, skipped: skipped.length };
  },
  removeWorkstation: (root) => follow(workstations.remove(configDir(), root)),
  openWorkstation: (root) => follow(workstations.open(configDir(), root)),

  scanWorkstation: (root) => read("scan", listed(root)),
  lastEdited: (root, paths) => read("lastEdited", listed(root), paths, EDITED_WORKER),
  guessStack: (root, path) => scan.guessStack(inside(root, path)),
  registerProject: (root, entry) => scan.register(listed(root), entry),
  setTags: (root, path, tags) => scan.setTags(listed(root), path, tags),
  openFolder: async (root, path) => {
    const error = await shell.openPath(inside(root, path));
    if (error) throw new Error(error);
  },

  gitStatus: (root, paths) => {
    const stored = listed(root);
    const folders = paths.flatMap((path) => {
      try {
        return [{ path, folder: folderOf(stored, path) }];
      } catch {
        return []; // Gone since the scan; the next one drops it.
      }
    });
    return read("statuses", folders);
  },
  gitOverview: async (root, path) => {
    const overview = await read("overview", repoAt(root, path));
    if (!overview) throw new Error("git couldn't read this repo. Is git installed?");
    return overview;
  },
  gitDiffs: (root, path, files) => read("diffs", repoAt(root, path), files.slice(0, PAGE_LIMIT)),
  gitCommits: (root, path, skip, limit) => read("commits", repoAt(root, path), skip, Math.min(limit, PAGE_LIMIT)),
  gitPull: (root, path) => git.pull(repoAt(root, path)),
  openRepoPage: async (root, path) => {
    const page = await git.webUrl(repoAt(root, path));
    if (!page) throw new Error("This repo has no remote with a web page.");
    await shell.openExternal(page);
  },

  updateStatus: update.status,
  checkForUpdate: update.check,
  installUpdate: update.install,

  minimizeWindow: () => mainWindow()?.minimize(),
  toggleMaximizeWindow: () => {
    const window = mainWindow();
    if (window?.isMaximized()) window.unmaximize();
    else window?.maximize();
  },
  closeWindow: () => mainWindow()?.close(),
  isMaximized: () => mainWindow()?.isMaximized() ?? false,
};

// ── Checks ────────────────────────────────
const text: Check = (value) => typeof value === "string";
const texts: Check = (value) => Array.isArray(value) && value.every(text);
const count: Check = (value) => Number.isInteger(value) && (value as number) >= 0;
const switches: Check = (value) => isObject(value) && Object.values(value).every((on) => typeof on === "boolean");
const look: Check = (value) => {
  if (!isObject(value)) return false;
  const { theme, ...on } = value;
  return settings.isTheme(theme) && switches(on);
};
const entry: Check = (value) =>
  isObject(value) &&
  [value.name, value.path, value.kind, value.status, value.description].every(text) &&
  [value.stack, value.tags].every(texts) &&
  (value.owner === null || text(value.owner));

/** The shape of each command's arguments: the types stop at the window, so they're checked again here. */
const CHECKS: Record<Name, Check[]> = {
  appInfo: [],
  getSettings: [],
  setLook: [look],
  setPreferences: [switches],
  setFilters: [text, isObject],
  setPanelWidth: [text, (value) => value === null || count(value)],
  pickFolder: [],
  listWorkstations: [],
  addWorkstation: [text],
  setupWorkstation: [text],
  removeWorkstation: [text],
  openWorkstation: [text],
  scanWorkstation: [text],
  lastEdited: [text, texts],
  guessStack: [text, text],
  registerProject: [text, entry],
  setTags: [text, text, texts],
  openFolder: [text, text],
  gitStatus: [text, texts],
  gitOverview: [text, text],
  gitDiffs: [text, text, texts],
  gitCommits: [text, text, count, count],
  gitPull: [text, text],
  openRepoPage: [text, text],
  updateStatus: [],
  checkForUpdate: [],
  installUpdate: [],
  minimizeWindow: [],
  toggleMaximizeWindow: [],
  closeWindow: [],
  isMaximized: [],
};

const isName = (value: unknown): value is Name => typeof value === "string" && Object.hasOwn(CHECKS, value);

// ── Public API ────────────────────────────
/** Starts answering the window, which gets `startFrame`. An error goes back as its text. */
export function answerCommands(startFrame: Frame): void {
  frame = startFrame;
  ipcMain.handle("command", async (event, name: unknown, ...args: unknown[]): Promise<Answer<unknown>> => {
    try {
      const page = event.senderFrame;
      if (!page || page.parent || !isOwnPage(page.url)) throw new Error("This page can't use Workstation.");
      const checks = isName(name) ? CHECKS[name] : null;
      if (!checks || args.length !== checks.length || !checks.every((check, i) => check(args[i])))
        throw new Error(`Bad call: ${String(name)}`);
      const handler = HANDLERS[name as Name] as (...args: unknown[]) => unknown;
      return { value: await handler(...args) };
    } catch (error) {
      return { error: messageOf(error) };
    }
  });
}
