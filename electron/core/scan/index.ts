// Scan: the workstation's projects: every folder with a `.workstation` file, and every folder where the place rules say
// a project lives. One of those without a file is unregistered.

import { existsSync } from "node:fs";
import { join } from "node:path";
import type { Folder, Milestone, Project, Scan, Step } from "../../../shared/types";
import { isObject } from "../files";
import { compareForm } from "../paths";
import { FILE_NAME, type Found, findProjects, isRepo, subfolders } from "./layout";
import { type Entry, readFiles } from "./registry";

export { lastEdited } from "./edited";
export { affectsProjects } from "./layout";
export { register, setTags } from "./registry";
export { guess as guessStack } from "./stack";

// ── Constants ─────────────────────────────
/** A folder with one of these has its own docs or agent rules, so it's worth showing inside its project. */
const IMPORTANT = ["README.md", "AGENTS.md"];

// ── Private helpers ───────────────────────
const nameOf = (path: string) => path.split("/").filter(Boolean).at(-1) ?? path;

const textOf = (item: Record<string, unknown>, key: string) => {
  const value = item[key];
  return (typeof value === "string" ? value.trim() : "") || null;
};

// A milestone or one of its steps; null without a name.
function stepOf(item: Record<string, unknown>): Step | null {
  const name = textOf(item, "name");
  return name ? { name, done: item.done === true, description: textOf(item, "description") } : null;
}

// A file's `milestones`, read leniently: an item without a name is skipped and a missing `done` is false, so one badly
// written milestone never stops the file from loading. One with steps is done when they all are, whatever it says.
function milestonesOf(value: unknown): Milestone[] {
  const items = (list: unknown) => (Array.isArray(list) ? list.filter(isObject) : []);
  return items(value).flatMap((item) => {
    const own = stepOf(item);
    if (!own) return [];
    const steps = items(item.steps).flatMap((step) => stepOf(step) ?? []);
    const done = steps.length > 0 ? steps.every((s) => s.done) : own.done;
    return [{ ...own, done, track: textOf(item, "track"), steps }];
  });
}

function fromEntry({ milestones, ...entry }: Entry): Project {
  return {
    ...entry,
    archived: entry.path.startsWith("archive/"),
    registered: true,
    repo: false,
    folders: [],
    milestones: milestonesOf(milestones),
  };
}

// A project known only by its folder: one without a file, or whose file can't be read.
function fromFolder(path: string, kind: string, registered: boolean): Project {
  const empty = { stack: [], owner: null, status: "", description: "", tags: [], notes: null, milestones: undefined };
  return { ...fromEntry({ path, name: nameOf(path), kind, ...empty }), registered };
}

// The important folders one level inside a project that isn't a repo: repos, and folders with their own docs or rules.
// Hidden (`.agents/`) and support (`_sdk/`) folders, and folders that are projects themselves, are left out.
function foldersIn(root: string, project: string, projects: Set<string>): Folder[] {
  return subfolders(join(root, project))
    .filter((name) => !/^[._]/.test(name) && !projects.has(compareForm(`${project}${name}`)))
    .sort()
    .flatMap((name) => {
      const inner = join(root, project, name);
      const repo = isRepo(inner);
      const important = repo || IMPORTANT.some((file) => existsSync(join(inner, file)));
      return important ? [{ path: `${project}${name}/`, name, repo }] : [];
    });
}

// ── Public API ────────────────────────────
/** Every project of the workstation at `root`, sorted by path. A `.workstation` that can't be read still counts as its
 *  folder's file (so it isn't flagged as missing), with the reason in `errors`. */
export function scan(root: string): Scan {
  const found = new Map<string, Found>(findProjects(root).map((f) => [compareForm(f.path), f]));
  const { entries, broken } = readFiles(root);
  const known = [
    ...entries.map(fromEntry),
    ...broken.map(({ path }) => fromFolder(path, found.get(compareForm(path))?.kind ?? "", true)),
  ];
  const withFile = new Set(known.map((p) => compareForm(p.path)));
  const missing = [...found].filter(([form]) => !withFile.has(form)).map(([, f]) => fromFolder(f.path, f.kind, false));

  const projects = [...known, ...missing].sort((a, b) => (a.path < b.path ? -1 : 1));
  const paths = new Set(projects.map((p) => compareForm(p.path)));
  return {
    projects: projects.map((project) => {
      const repo = isRepo(join(root, project.path));
      return { ...project, repo, folders: repo ? [] : foldersIn(root, project.path, paths) };
    }),
    errors: broken.map(({ path, reason }) => `${path}${FILE_NAME} ${reason}`),
  };
}
