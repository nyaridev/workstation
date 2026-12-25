// Contract: everything the window can ask the main process, and what it hears back. The preload passes these through, the
// main process answers them (`electron/main/commands.ts`) and the window calls them (`src/lib/backend.ts`).

import type {
  AppInfo,
  Commit,
  FileDiff,
  GitOverview,
  GitStatuses,
  Listing,
  Look,
  NewEntry,
  Preferences,
  Scan,
  Settings,
  SetupResult,
  UpdateStatus,
} from "./types";

/** Every command by name. `root` is always a listed workstation, and `path` a folder inside it. */
export interface Commands {
  appInfo(): AppInfo;

  getSettings(): Settings;
  setLook(look: Look): Settings;
  setPreferences(preferences: Preferences): Settings;
  setFilters(root: string, filters: unknown): void;
  setPanelWidth(panel: string, width: number | null): void;

  /** Asks the user for a folder; null when cancelled. Only a folder picked here can be added or set up. */
  pickFolder(): string | null;
  listWorkstations(): Listing;
  addWorkstation(root: string): Listing;
  setupWorkstation(root: string): SetupResult;
  removeWorkstation(root: string): Listing;
  openWorkstation(root: string): Listing;

  scanWorkstation(root: string): Scan;
  lastEdited(root: string, paths: string[]): Record<string, number>;
  guessStack(root: string, path: string): string[];
  registerProject(root: string, entry: NewEntry): void;
  setTags(root: string, path: string, tags: string[]): void;
  openFolder(root: string, path: string): void;

  gitStatus(root: string, paths: string[]): GitStatuses;
  gitOverview(root: string, path: string): GitOverview;
  gitDiffs(root: string, path: string, files: string[]): FileDiff[];
  gitCommits(root: string, path: string, skip: number, limit: number): Commit[];
  gitPull(root: string, path: string): number;
  openRepoPage(root: string, path: string): void;

  updateStatus(): UpdateStatus;
  checkForUpdate(): UpdateStatus;
  installUpdate(): void;

  minimizeWindow(): void;
  toggleMaximizeWindow(): void;
  closeWindow(): void;
  isMaximized(): boolean;
}

/** What the main process reports on its own, with what each carries. */
export interface Events {
  /** A workstation's projects may have changed; its root. */
  "projects-changed": string;
  "update-changed": UpdateStatus;
  "maximized-changed": boolean;
}

/** A command's answer. Its error crosses as text: an `Error` thrown over IPC arrives wrapped in Electron's own words. */
export type Answer<T> = { value: T } | { error: string };

/** What the preload puts on `window.workstation`. */
export interface Bridge {
  call<K extends keyof Commands>(
    command: K,
    ...args: Parameters<Commands[K]>
  ): Promise<Answer<ReturnType<Commands[K]>>>;
  /** Calls `handler` on every report of `event`; returns a function that stops. */
  on<K extends keyof Events>(event: K, handler: (payload: Events[K]) => void): () => void;
}

/** The end of the error for adding a folder that isn't a workstation; the window then offers to set it up. */
export const NOT_A_WORKSTATION = "has no .workstation file";
