// Boundary check: each part of the app imports only what it may, so the window stays locked down and the core stays
// testable without Electron. The rules are RULES below.

import { readdirSync, readFileSync } from "node:fs";
import { isBuiltin } from "node:module";
import { join } from "node:path";

// ── Constants ─────────────────────────────
const IMPORT = /(?:\bfrom\s*|\bimport\s*\(?\s*)["']([^"']+)["']/g;
const isElectron = (name) => /^electron(-|\/|$)/.test(name);
const reaches = (folder) => (name) => name.startsWith(".") && name.split("/").includes(folder);

const RULES = [
  { in: "src", not: isElectron, why: "the window has no Electron: ask through src/lib/backend.ts" },
  { in: "src", not: isBuiltin, why: "the window has no Node: ask through src/lib/backend.ts" },
  { in: "src", not: reaches("electron"), why: "the window shares only shared/ with the main process" },
  { in: "shared", not: (name) => !name.startsWith("./"), why: "shared/ holds only types and plain values" },
  { in: "electron", not: reaches("src"), why: "the main process shares only shared/ with the window" },
  {
    in: join("electron", "core"),
    not: isElectron,
    why: "the core runs without Electron: that part goes in electron/main",
  },
  { in: join("electron", "core"), not: reaches("main"), why: "electron/main calls the core, never the other way" },
];
/** The one file that may name the bridge the preload sets. */
const BACKEND = join("src", "lib", "backend.ts");

// ── Check ─────────────────────────────────
const problems = [];
for (const root of ["src", "shared", "electron"]) {
  for (const file of readdirSync(root, { recursive: true })) {
    if (!/\.tsx?$/.test(file)) continue;
    const path = join(root, file);
    const text = readFileSync(path, "utf8");
    for (const [, name] of text.matchAll(IMPORT))
      for (const rule of RULES)
        if (path.startsWith(join(rule.in, "/")) && rule.not(name))
          problems.push(`${path} imports ${name}: ${rule.why}`);
    if (root === "src" && path !== BACKEND && text.includes("window.workstation"))
      problems.push(`${path} uses window.workstation: ask through ${BACKEND}`);
  }
}
for (const problem of problems) console.error(`boundary  ${problem}`);
process.exit(problems.length > 0 ? 1 : 0);
