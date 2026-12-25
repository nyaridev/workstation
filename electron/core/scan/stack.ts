// Stack: guesses what a project is built with from marker files, to prefill the Register form. A game home keeps its
// code in `game/`, so that folder is looked at too. It's a guess; the user edits it.

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isObject } from "../files";

// ── Constants ─────────────────────────────
/** Files whose presence names a stack item. */
const MARKERS = [
  ["project.godot", "Godot"],
  ["default.project.json", "Roblox"],
  ["ume.yaml", "ume"],
  ["Cargo.toml", "Rust"],
  ["src-tauri", "Tauri"],
  ["pyproject.toml", "Python"],
  ["uv.lock", "uv"],
] as const;
/** `package.json` dependencies worth naming. */
const PACKAGES = [
  ["@tauri-apps/api", "Tauri"],
  ["react", "React"],
  ["svelte", "Svelte"],
  ["vue", "Vue"],
  ["hono", "Hono"],
  ["electron", "Electron"],
  ["vite", "Vite"],
] as const;

// ── Private helpers ───────────────────────
// What a Node project's package.json says: TypeScript or JS, then its notable dependencies.
function node(dir: string): string[] {
  let text: string;
  try {
    text = readFileSync(join(dir, "package.json"), "utf8");
  } catch {
    return [];
  }
  const language = existsSync(join(dir, "tsconfig.json")) ? "TypeScript" : "JS";
  try {
    const json: unknown = JSON.parse(text);
    const lists = isObject(json) ? [json.dependencies, json.devDependencies].filter(isObject) : [];
    return [language, ...PACKAGES.filter(([name]) => lists.some((list) => name in list)).map(([, item]) => item)];
  } catch {
    return [language];
  }
}

function look(dir: string): string[] {
  return [...MARKERS.filter(([file]) => existsSync(join(dir, file))).map(([, item]) => item), ...node(dir)];
}

// ── Public API ────────────────────────────
/** The stack items found in `dir` and its `game/` folder, without repeats. */
export function guess(dir: string): string[] {
  return [...new Set([...look(dir), ...look(join(dir, "game"))])];
}
