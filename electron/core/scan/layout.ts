// Layout: the place rules that say where projects live, the same as the workstation's `scan-projects.ps1`. A change to
// `PLACES` goes into that script and the kit too.

import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { safe } from "../paths";

// ── Constants ─────────────────────────────
/** A project's own file, in its main folder; at the workstation root it marks the workstation. */
export const FILE_NAME = ".workstation";

/** Folders never looked into: dependencies, build output and caches. */
export const SKIP = new Set([
  "node_modules",
  ".venv",
  "venv",
  "__pycache__",
  ".godot",
  "target",
  ".git",
  "Library",
  "Temp",
  "obj",
]);

/** How far below a suite folder its repos can sit (`frameworks/ume/<group>/<repo>/`). */
const SUITE_DEPTH = 2;

/** Where projects live: `depth` folder levels below `base` (`games/<engine>/<game>/` is depth 2). */
const PLACES = [
  { base: "games", depth: 2, kind: "game" },
  { base: "mods", depth: 1, kind: "mod" },
  { base: "emulators", depth: 1, kind: "emulator" },
  { base: "apps", depth: 2, kind: "app" },
  { base: "tools", depth: 1, kind: "tool" },
  { base: "frameworks", depth: 1, kind: "framework" },
  { base: "assets/packs", depth: 1, kind: "asset-pack" },
  { base: "ideas", depth: 1, kind: "idea" },
  { base: "research", depth: 1, kind: "research" },
  { base: "external", depth: 2, kind: "external" },
];

// ── Types ─────────────────────────────────
/** A project folder found on disk. */
export interface Found {
  /** From the workstation root, forward slashes, trailing slash: `games/roblox/fish-dive/`. */
  path: string;
  kind: string;
  /** Under `archive/`. */
  archived: boolean;
}

// ── Private helpers ───────────────────────
// The visible sub-folders of `dir`, sorted; a missing folder has none. Links aren't folders here.
function children(dir: string, skipHidden: boolean): string[] {
  return subfolders(dir)
    .filter((name) => !name.startsWith("_") && !SKIP.has(name) && !(skipHidden && name.startsWith(".")))
    .sort();
}

// Relative folder paths `depth` levels below `rel` (which ends with a slash).
function walk(root: string, rel: string, depth: number): string[] {
  const names = children(join(root, rel), true);
  if (depth === 1) return names.map((name) => `${rel}${name}/`);
  return names.flatMap((name) => walk(root, `${rel}${name}/`, depth - 1));
}

// Repos inside a suite: its children, and their children when a child isn't a repo.
function suiteRepos(root: string, suite: string): string[] {
  return children(join(root, suite), false).flatMap((name) => {
    const rel = `${suite}${name}/`;
    if (isRepo(join(root, rel))) return [rel];
    return children(join(root, rel), false)
      .map((inner) => `${rel}${inner}/`)
      .filter((inner) => isRepo(join(root, inner)));
  });
}

// ── Public API ────────────────────────────
/** Whether `dir` is a git repo's folder (`.git` is a file in a linked worktree). */
export function isRepo(dir: string): boolean {
  return existsSync(join(dir, ".git"));
}

/** The names of the folders in `dir`, links left out; none when it can't be read. */
export function subfolders(dir: string): string[] {
  try {
    return readdirSync(dir, { withFileTypes: true })
      .filter((entry) => entry.isDirectory())
      .map((entry) => entry.name);
  } catch {
    return [];
  }
}

/** Every project folder in the workstation at `root`, archived ones included. Sandbox experiments aren't projects. */
export function findProjects(root: string): Found[] {
  return ["", "archive/"].flatMap((prefix) => {
    const archived = prefix !== "";
    return PLACES.flatMap(({ base, depth, kind }) => {
      if (!safe(root, prefix + base)) return [];
      return walk(root, `${prefix}${base}/`, depth).flatMap((path): Found[] => {
        // A framework folder that isn't a repo is a suite of repos.
        if (base !== "frameworks" || isRepo(join(root, path))) return [{ path, kind, archived }];
        const repos = suiteRepos(root, path).map((repo) => ({ path: repo, kind: "framework", archived }));
        return [...repos, { path, kind: "suite", archived }];
      });
    });
  });
}

/**
 * Whether a change at `changed` (from the workstation root) can add, remove or reshape a project, or touches a project's
 * `.workstation`. `structural` is true for a create, delete or rename; plain edits only count for a `.workstation`
 * (Windows also reports a folder as edited when something inside it changes). Changes inside project folders (code,
 * assets), in support folders (`_meta/`) and in skipped folders are ignored.
 */
export function affectsProjects(changed: string, structural: boolean): boolean {
  const parts = changed.split(process.platform === "win32" ? /[\\/]/ : "/").filter(Boolean);
  const last = parts.at(-1);
  if (parts.slice(0, -1).some((part) => SKIP.has(part) || part.startsWith("_"))) return false;
  if (last === FILE_NAME) return parts.length > 1;
  if (!structural || !last) return false;
  if (parts[0] === "archive") parts.shift();
  // A new or removed `.git` turns a folder into a repo or back, one level below the project.
  const git = last === ".git" ? 1 : 0;
  return PLACES.some(({ base, depth }) => {
    const names = base.split("/");
    const under = names.every((name, i) => i >= parts.length || name === parts[i]);
    return under && parts.length <= names.length + depth + (base === "frameworks" ? SUITE_DEPTH : 0) + git;
  });
}
