// Workstations: the user's list of workstation roots, saved in the app's config folder. Only `workstations.json` there
// is ever written; workstation folders are only checked, never changed.

import { readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { NOT_A_WORKSTATION } from "../../shared/contract";
import type { Listing } from "../../shared/types";
import { codeOf, isObject, messageOf, parseJson, saveFile } from "./files";
import { safe, samePath } from "./paths";

// ── Constants ─────────────────────────────
const FILE = "workstations.json";
/** The file that makes a folder a workstation root; projects have one too, with other contents. */
const MARKER = ".workstation";

// ── Types ─────────────────────────────────
interface Saved {
  workstations: { name: string; root: string }[];
  open: string | null;
}

// ── Private helpers ───────────────────────
function check(value: unknown): Saved {
  const fine =
    isObject(value) &&
    Array.isArray(value.workstations) &&
    value.workstations.every((w) => isObject(w) && typeof w.name === "string" && typeof w.root === "string") &&
    (value.open == null || typeof value.open === "string");
  if (!fine) throw new Error("it isn't a workstation list");
  const { workstations, open } = value as unknown as Saved;
  return { workstations: workstations.map(({ name, root }) => ({ name, root })), open: open ?? null };
}

function load(config: string): Saved {
  const path = join(config, FILE);
  let text: string;
  try {
    text = readFileSync(path, "utf8");
  } catch (error) {
    if (codeOf(error) === "ENOENT") return { workstations: [], open: null };
    throw new Error(`Can't read ${path}: ${messageOf(error)}`);
  }
  try {
    return check(parseJson(text));
  } catch (error) {
    throw new Error(`${path} is damaged (${messageOf(error)}). Fix it or move it away.`);
  }
}

function listing(saved: Saved): Listing {
  return {
    workstations: saved.workstations.map((w) => ({ ...w, available: isWorkstation(w.root) })),
    open: saved.open,
  };
}

function save(config: string, saved: Saved): Listing {
  const path = join(config, FILE);
  try {
    saveFile(path, `${path}.tmp`, `${JSON.stringify(saved, null, 2)}\n`);
  } catch (error) {
    throw new Error(`Can't save ${path}: ${messageOf(error)}`);
  }
  return listing(saved);
}

const find = (saved: Saved, root: string) => saved.workstations.find((w) => samePath(w.root, root));

// ── Public API ────────────────────────────
/** Whether `root` holds a workstation's own marker, `{ "version": 1 }`. A project's record isn't one. */
export function isWorkstation(root: string): boolean {
  if (!safe(root, MARKER)) return false;
  try {
    const value: unknown = JSON.parse(readFileSync(join(root, MARKER), "utf8").replace(/^\uFEFF/, ""));
    return isObject(value) && Object.keys(value).length === 1 && value.version === 1;
  } catch {
    return false;
  }
}

/** The saved workstations, or an empty list on first run. */
export function list(config: string): Listing {
  return listing(load(config));
}

/** The saved spelling of a listed root. Every command that names a workstation goes through this. */
export function listedRoot(config: string, root: string): string {
  const found = find(load(config), root);
  if (!found) throw new Error(`${root} isn't in the list.`);
  return found.root;
}

/** Adds a workstation (if it isn't listed yet; the first spelling wins) and opens it. */
export function add(config: string, root: string): Listing {
  if (!isWorkstation(root)) throw new Error(`${root} isn't a workstation: it ${NOT_A_WORKSTATION}.`);
  const saved = load(config);
  let entry = find(saved, root);
  if (!entry) {
    entry = { name: basename(root) || root, root };
    saved.workstations.push(entry);
  }
  saved.open = entry.root;
  return save(config, saved);
}

/** Forgets a workstation (its folder is untouched). If it was open, the first one left opens. */
export function remove(config: string, root: string): Listing {
  const saved = load(config);
  saved.workstations = saved.workstations.filter((w) => !samePath(w.root, root));
  if (saved.open !== null && samePath(saved.open, root)) saved.open = saved.workstations[0]?.root ?? null;
  return save(config, saved);
}

/** Makes a listed workstation the open one. */
export function open(config: string, root: string): Listing {
  const stored = listedRoot(config, root);
  return save(config, { ...load(config), open: stored });
}
