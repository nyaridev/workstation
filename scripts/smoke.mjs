// Smoke test: starts the app hidden in the tray, on a made-up workstation and a data folder of its own, and checks from
// inside its window what unit tests can't: it loads, the bridge answers, bad calls are refused, the lockdown holds and a
// new project shows up by itself. Never shows a window or touches the user's settings.
// Usage: node scripts/smoke.mjs [path to an installed or packaged app]   (default: the build in out/)

import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

// ── A made-up workstation ─────────────────
const folder = mkdtempSync(join(tmpdir(), "workstation-smoke-"));
const [data, root] = [join(folder, "data"), join(folder, "ws")];
const write = (path, value) => {
  mkdirSync(join(path, ".."), { recursive: true });
  writeFileSync(path, typeof value === "string" ? value : JSON.stringify(value));
};
write(join(root, ".workstation"), { version: 1 });
write(join(root, "tools/rename/.workstation"), {
  name: "Rename",
  kind: "tool",
  stack: [],
  owner: null,
  status: "released",
  description: "Renames files.",
  tags: ["cli"],
});
write(join(root, "tools/rename/notes.md"), "x");
// An empty Electron archive, as in any built Electron project: 4, the header's size, then the header with its own sizes.
const archive = join(root, "tools/rename/app.asar");
const sizes = [4, 20, 16, 12].map((n) => Buffer.from(Uint32Array.of(n).buffer));
writeFileSync(archive, Buffer.concat([...sizes, Buffer.from('{"files":{}}')]));
write(join(data, "workstations.json"), { workstations: [{ name: "Smoke", root }], open: root });

// ── The app ───────────────────────────────
const packaged = process.argv[2];
const program = packaged ?? createRequire(import.meta.url)("electron");
const flags = [`--user-data-dir=${data}`, "--remote-debugging-port=0", "--minimized"];
// A CI machine's Linux has no sandbox helper set up for a program that isn't installed.
if (process.platform === "linux" && process.env.CI) flags.push("--no-sandbox");
const app = spawn(program, packaged ? flags : [".", ...flags], { stdio: ["ignore", "pipe", "pipe"] });
let output = "";
for (const stream of [app.stdout, app.stderr]) stream.on("data", (chunk) => (output += chunk));

async function until(what, job, limit = 20_000) {
  const end = Date.now() + limit;
  while (Date.now() < end) {
    const found = await job().catch(() => null);
    if (found) return found;
    if (app.exitCode !== null) throw new Error(`the app quit (${app.exitCode}) before ${what}`);
    await sleep(100);
  }
  throw new Error(`no ${what} within ${limit / 1000} s`);
}

/** Runs `code` in the window and returns its value. */
async function connect() {
  const port = await until("debugging port", async () => {
    const file = [join(data, "browser/DevToolsActivePort"), join(data, "DevToolsActivePort")].find(existsSync);
    return file && readFileSync(file, "utf8").split("\n")[0];
  });
  const page = await until("window", async () => {
    const pages = await (await fetch(`http://127.0.0.1:${port}/json`)).json();
    return pages.find((p) => p.type === "page" && p.url.startsWith("app://"));
  });
  const socket = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((resolve, reject) => {
    socket.onopen = resolve;
    socket.onerror = reject;
  });
  let id = 0;
  return (code) =>
    new Promise((resolve, reject) => {
      const mine = ++id;
      const listen = ({ data: text }) => {
        const answer = JSON.parse(text);
        if (answer.id !== mine) return;
        socket.removeEventListener("message", listen);
        const { result, exceptionDetails } = answer.result;
        if (exceptionDetails) reject(new Error(exceptionDetails.exception?.description ?? exceptionDetails.text));
        else resolve(result.value);
      };
      socket.addEventListener("message", listen);
      const params = {
        expression: `(async () => (${code}))()`,
        awaitPromise: true,
        returnByValue: true,
        allowUnsafeEvalBlockedByCSP: false,
      };
      socket.send(JSON.stringify({ id: mine, method: "Runtime.evaluate", params }));
    });
}

function canRename(path) {
  try {
    renameSync(path, `${path}.moved`);
    return true;
  } catch {
    return false;
  }
}

// ── Checks ────────────────────────────────
const failures = [];
let checks = 0;
const check = (name, passed, seen) => {
  checks++;
  if (!passed) failures.push(`${name}${seen === undefined ? "" : `: ${JSON.stringify(seen)}`}`);
};

try {
  const run = await connect();
  const call = (name, ...args) =>
    run(`window.workstation.call(${[name, ...args].map((a) => JSON.stringify(a)).join(",")})`);

  const text = await until("project list", async () => {
    const found = await run("document.body.innerText");
    return found.includes("Rename") && found;
  });
  check("the list shows the status", text.includes("released"), text.slice(0, 200));
  check("the window is hidden", await run('document.visibilityState === "hidden"'));

  const { value: info } = await call("appInfo");
  const version = JSON.parse(readFileSync(join(import.meta.dirname, "../package.json"), "utf8")).version;
  check("the version is package.json's", info?.version === version, info);
  const { value: edited } = await call("lastEdited", root, ["tools/rename/"]);
  check("edit times come from the worker", edited?.["tools/rename/"] > 0, edited);
  // Electron opens an archive it looks into and keeps it open, which would block that project's next build on Windows.
  check("other apps' archives aren't kept open", canRename(archive));
  const { value: stack } = await call("guessStack", root, "tools/rename/");
  check("a stack guess answers", Array.isArray(stack), stack);

  check("tags are saved", !("error" in (await call("setTags", root, "tools/rename/", ["cli", "files"]))));
  check("in the file", readFileSync(join(root, "tools/rename/.workstation"), "utf8").includes('["cli", "files"]'));

  // What the window must never get to do.
  for (const [why, ...args] of [
    ["an unlisted workstation", "scanWorkstation", folder],
    ["a path that leaves it", "openFolder", root, "../"],
    ["a folder nobody picked", "addWorkstation", root],
    ["setting up a folder nobody picked", "setupWorkstation", folder],
    ["a wrong argument", "setTags", root, "tools/rename/", "cli"],
    ["a missing argument", "scanWorkstation"],
    ["an unknown command", "constructor"],
  ])
    check(`refuses ${why}`, "error" in (await call(...args)));
  check("no Node in the window", await run('typeof require === "undefined" && typeof process === "undefined"'));
  check("no other network address", await run('fetch("https://example.com").then(() => false, () => true)'));
  check("no code from text", await run('(() => { try { return !eval("1"); } catch { return true; } })()'));
  check("no new windows", await run('window.open("https://example.com") === null'));

  mkdirSync(join(root, "tools/fresh"));
  await until("new project in the list", async () => (await run("document.body.innerText")).includes("fresh"), 5000)
    .then(() => check("a new folder shows by itself", true))
    .catch((error) => check("a new folder shows by itself", false, error.message));
} catch (error) {
  failures.push(error.message);
} finally {
  app.kill();
  if (app.exitCode === null) await Promise.race([new Promise((resolve) => app.once("exit", resolve)), sleep(5000)]);
  rmSync(folder, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
}

for (const failure of failures) console.error(`failed  ${failure}`);
if (failures.length > 0 && output.trim()) console.error(output.trim().split("\n").slice(-15).join("\n"));
console.log(`Smoke: ${checks} checks, ${failures.length} failures`);
process.exit(failures.length > 0 ? 1 : 0);
