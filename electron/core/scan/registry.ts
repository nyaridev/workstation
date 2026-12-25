// Registry: each project's `.workstation` file (format: `docs/workstation-file.md`), found by walking the workstation a
// few levels deep. A project's path is where its file is, so the file has none. One bad file never hides the rest, and a
// write changes only what it's for: other keys and their order survive.

import { existsSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { isTag, KINDS, STATUSES } from "../../../shared/entry";
import type { NewEntry } from "../../../shared/types";
import { codeOf, isObject, messageOf, parseJson, saveFile } from "../files";
import { folderOf, partsOf, plain, safe } from "../paths";
import { FILE_NAME, isRepo, SKIP, subfolders } from "./layout";

// ── Constants ─────────────────────────────
/** How many folder levels below the root a project can sit. The deepest place is a suite repo in a group,
 *  `frameworks/<suite>/<group>/<repo>/`. Under `archive/`, one more. */
const MAX_DEPTH = 4;

// ── Types ─────────────────────────────────
/** One project's file, checked: missing keys are empty, and `milestones` is as written. */
export interface Entry extends NewEntry {
  notes: string | null;
  milestones: unknown;
}

/** Every `.workstation` of a workstation: the ones read, and why the others couldn't be. */
export interface Files {
  entries: Entry[];
  broken: { path: string; reason: string }[];
}

// ── Private helpers ───────────────────────
const fileOf = (root: string, path: string) => join(root, path, FILE_NAME);

// The project folders below `rel` holding a `.workstation`, `depth` levels down at most. Support (`_meta/`) and skipped
// folders aren't looked into, nor are repos (a project's repo holds no other project) or links.
function walk(root: string, rel: string, depth: number, out: string[]): void {
  for (const name of subfolders(join(root, rel))) {
    if (name.startsWith("_") || SKIP.has(name)) continue;
    const path = `${rel}${name}/`;
    if (statSync(fileOf(root, path), { throwIfNoEntry: false })?.isFile()) out.push(path);
    const below = path === "archive/" ? depth : depth - 1;
    if (below > 0 && !isRepo(join(root, path))) walk(root, path, below, out);
  }
}

function readOne(root: string, path: string): Entry {
  const file = fileOf(root, path);
  if (!plain(file)) throw new Error("is a link, so it isn't read");
  try {
    const value = parseJson(readFileSync(file, "utf8"));
    if (!isObject(value)) throw new Error("it isn't a JSON object");
    const text = (key: string) => {
      const found = value[key] ?? (key in value ? null : "");
      if (typeof found !== "string") throw new Error(`"${key}" must be text`);
      return found;
    };
    const optional = (key: string) => (value[key] == null ? null : text(key));
    const list = (key: string) => {
      const found = key in value ? value[key] : [];
      if (!Array.isArray(found) || found.some((item) => typeof item !== "string"))
        throw new Error(`"${key}" must be a list of text`);
      return found as string[];
    };
    return {
      name: text("name"),
      path,
      kind: text("kind"),
      stack: list("stack"),
      owner: optional("owner"),
      status: text("status"),
      description: text("description"),
      tags: list("tags"),
      notes: optional("notes"),
      milestones: value.milestones,
    };
  } catch (error) {
    throw new Error(`can't be read: ${messageOf(error)}`);
  }
}

// Pretty-prints like a hand-written file: two-space indent, lists of plain values on one line.
function print(value: unknown, indent = ""): string {
  const inner = `${indent}  `;
  if (Array.isArray(value)) {
    if (!value.some((item) => typeof item === "object" && item !== null))
      return `[${value.map((item) => JSON.stringify(item)).join(", ")}]`;
    return `[\n${value.map((item) => inner + print(item, inner)).join(",\n")}\n${indent}]`;
  }
  if (isObject(value) && Object.keys(value).length > 0) {
    const lines = Object.entries(value).map(([key, item]) => `${inner}${JSON.stringify(key)}: ${print(item, inner)}`);
    return `{\n${lines.join(",\n")}\n${indent}}`;
  }
  return JSON.stringify(value);
}

function write(root: string, path: string, value: unknown): void {
  const file = fileOf(root, path);
  try {
    saveFile(file, `${file}.tmp`, `${print(value)}\n`, true);
  } catch (error) {
    throw new Error(`Can't save ${path}${FILE_NAME}: ${messageOf(error)}`);
  }
}

function checkTags(tags: string[]): void {
  const bad = tags.find((tag) => !isTag(tag));
  if (bad !== undefined) throw new Error(`"${bad}" isn't a tag: use lowercase letters, digits and dashes (co-op).`);
}

// The documented form of a project path: forward slashes, a trailing slash, nothing that leaves the workstation.
function normalizePath(path: string): string {
  const parts = partsOf(path.trim());
  if (!parts || parts.length === 0) throw new Error(`"${path}" isn't a project path inside the workstation.`);
  return `${parts.join("/")}/`;
}

// ── Public API ────────────────────────────
/** Every project's `.workstation` under `root`. */
export function readFiles(root: string): Files {
  const paths: string[] = [];
  walk(root, "", MAX_DEPTH, paths);
  const files: Files = { entries: [], broken: [] };
  for (const path of paths.sort()) {
    try {
      files.entries.push(readOne(root, path));
    } catch (error) {
      files.broken.push({ path, reason: messageOf(error) });
    }
  }
  return files;
}

/** Writes a `.workstation` into a project folder that has none. */
export function register(root: string, entry: NewEntry): void {
  const path = normalizePath(entry.path);
  const [name, description] = [entry.name.trim(), entry.description.trim()];
  const { kind, stack, owner, status, tags } = entry;
  if (!name || !description) throw new Error("A project needs a name and a one-sentence description.");
  if (!KINDS.some((k) => k === kind) || !STATUSES.some((s) => s === status))
    throw new Error(`Unknown kind "${kind}" or status "${status}".`);
  checkTags(tags);
  folderOf(root, path);
  if (existsSync(fileOf(root, path))) throw new Error(`${path} already has a ${FILE_NAME}.`);
  write(root, path, { name, kind, stack, owner, status, description, tags });
}

/** Replaces the tags in the `.workstation` of the project at `path`. */
export function setTags(root: string, projectPath: string, tags: string[]): void {
  checkTags(tags);
  const path = normalizePath(projectPath);
  if (!safe(root, path + FILE_NAME)) throw new Error(`${path}${FILE_NAME} is a link, so it isn't changed.`);
  let text: string;
  try {
    text = readFileSync(fileOf(root, path), "utf8");
  } catch (error) {
    if (codeOf(error) === "ENOENT") throw new Error(`${path} has no ${FILE_NAME}.`);
    throw new Error(`Can't read ${path}${FILE_NAME}: ${messageOf(error)}`);
  }
  let value: unknown;
  try {
    value = parseJson(text);
  } catch (error) {
    throw new Error(`${path}${FILE_NAME} can't be read: ${messageOf(error)}`);
  }
  if (!isObject(value)) throw new Error(`${path}${FILE_NAME} isn't a JSON object.`);
  value.tags = tags;
  write(root, path, value);
}
