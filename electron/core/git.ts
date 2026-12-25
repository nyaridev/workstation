// Git: a repo's branch, uncommitted changes, unpushed commits and remote, read with the `git` command, and a
// fast-forward pull the user asks for. The overview reads diffs and commits a page at a time, so a big repo opens as
// fast as a small one. Nothing is reported when git isn't installed or a folder isn't a repo.

import { type ChildProcess, execFile, spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { join } from "node:path";
import type { Commit, FileDiff, GitOverview, GitStatus, GitStatuses } from "../../shared/types";
import { codeOf } from "./files";
import { pool } from "./pool";

// ── Constants ─────────────────────────────
/** How many repos are read at the same time. */
const PARALLEL = 8;
/** A file's diff past this many lines is cut, so a generated file can't flood the panel. */
export const MAX_DIFF_LINES = 400;
/** How long a pull waits for the remote to answer before saying it can't be reached. */
const REACH_MS = 8000;
const NO_GIT = "git isn't installed, or isn't on the PATH.";

// ── Types ─────────────────────────────────
type Change = GitOverview["changes"][number];

/** What `git status --porcelain=v2 --branch` says in one run. */
export interface Porcelain {
  /** The branch, or the short commit of a detached HEAD. */
  branch: string;
  /** Null without an upstream, or when it's gone from the remote. */
  upstream: string | null;
  /** Commits here and not on the upstream, and the other way round; null without one. */
  ahead: number | null;
  behind: number | null;
  changes: Change[];
}

// ── Private helpers ───────────────────────
// No prompts (there's no console to answer in), and no optional locks, so a status read never holds the index while the
// user's own tools work in the repo. `windowsHide` keeps a console from flashing.
const options = (cwd: string) => ({
  cwd,
  windowsHide: true,
  env: { ...process.env, GIT_TERMINAL_PROMPT: "0", GIT_OPTIONAL_LOCKS: "0" },
});

// Runs git in `dir`: its output, or an error with what it printed.
function run(dir: string, args: string[]): Promise<string> {
  return new Promise((resolve, reject) => {
    execFile("git", args, { ...options(dir), maxBuffer: Number.POSITIVE_INFINITY }, (error, stdout, stderr) => {
      if (!error) resolve(stdout);
      else reject(new Error(codeOf(error) === "ENOENT" ? NO_GIT : stderr.trim()));
    });
  });
}

// The output as it is, or null when git is missing or the command fails.
const gitRaw = (dir: string, args: string[]) => run(dir, args).catch(() => null);

/** The trimmed output, or null when git is missing or the command fails. */
export const git = async (dir: string, args: string[]) => (await gitRaw(dir, args))?.trim() ?? null;

const linesOf = (text: string) => text.split(/\r?\n/).filter((line, i, all) => line !== "" || i < all.length - 1);

async function count(dir: string, args: string[]): Promise<number | null> {
  const text = await git(dir, ["rev-list", "--count", ...args]);
  return text ? Number(text) : null;
}

// Stops `child` and everything it started, and settles once they're stopped. On Windows `git` is a launcher for the
// real one, which would otherwise keep running with its helpers; elsewhere the child leads its own process group
// (`detached`).
async function stopTree(child: ChildProcess): Promise<void> {
  if (!child.pid) return;
  if (process.platform === "win32") {
    const args = ["/T", "/F", "/PID", String(child.pid)];
    await new Promise<void>((done) => execFile("taskkill", args, { windowsHide: true }, () => done()));
    return;
  }
  try {
    process.kill(-child.pid, "SIGKILL");
  } catch {
    child.kill("SIGKILL");
  }
}

// git's reason in one line, without its "fatal: " prefixes.
function reasonOf(text: string): string {
  const reason = linesOf(text).map((line) => line.replace(/^(fatal: )+/, "").trim());
  return reason.join(" ") || "git couldn't pull this repo.";
}

// Checks the repo's remote answers within `limit` ms. `ls-remote` only reads, so stopping it early is safe.
function reach(repo: string, limit: number): Promise<void> {
  return new Promise((resolve, reject) => {
    const child = spawn("git", ["ls-remote", "--quiet", "--heads"], {
      ...options(repo),
      stdio: ["ignore", "ignore", "pipe"],
      detached: process.platform !== "win32",
    });
    let reason = "";
    child.stderr.on("data", (chunk) => {
      reason += chunk;
    });
    let late = false;
    const timer = setTimeout(async () => {
      late = true;
      await stopTree(child);
      const seconds = limit / 1000;
      reject(new Error(`Couldn't reach the remote in ${seconds} seconds. Check the connection, then try again.`));
    }, limit);
    child.on("error", () => {
      clearTimeout(timer);
      reject(new Error(NO_GIT));
    });
    child.on("close", (code) => {
      clearTimeout(timer);
      if (late) return;
      if (code === 0) resolve();
      else reject(new Error(reasonOf(reason)));
    });
  });
}

// The repo's branch, upstream and uncommitted files in one git run, paths unquoted so they match what `diffs` names. One
// run instead of five is what keeps the list's badges quick on Windows.
async function porcelain(repo: string): Promise<Porcelain | null> {
  const text = await gitRaw(repo, ["-c", "core.quotepath=false", "status", "--porcelain=v2", "--branch"]);
  return text === null ? null : parsePorcelain(text);
}

// The commits not pushed: those not on the upstream, or without one, on no remote at all.
async function unpushedCommits(repo: string): Promise<Set<string>> {
  const text =
    (await git(repo, ["rev-list", "@{u}..HEAD"])) ?? (await git(repo, ["rev-list", "HEAD", "--not", "--remotes"]));
  return new Set(linesOf(text ?? ""));
}

// ── Parsers ───────────────────────────────
/** Reads `git status --porcelain=v2 --branch`: headers start with "# ", then one line per file. The path is the last
 *  field: after 8 others for a changed file, 9 for a renamed one (then a tab and the old path), 10 for a conflict. */
export function parsePorcelain(text: string): Porcelain {
  const out: Porcelain = { branch: "", upstream: null, ahead: null, behind: null, changes: [] };
  const fields: Record<string, number> = { "1": 8, "2": 9, u: 10 };
  let commit = "";
  for (const line of linesOf(text)) {
    const [kind = "", ...rest] = line.split(" ");
    if (kind === "#") {
      const value = rest.slice(1).join(" ");
      if (rest[0] === "branch.oid") commit = value;
      if (rest[0] === "branch.head") out.branch = value;
      if (rest[0] === "branch.upstream") out.upstream = value;
      if (rest[0] === "branch.ab") {
        const [ahead, behind] = value.split(" ").map((n) => Math.abs(Number(n)));
        out.ahead = ahead ?? null;
        out.behind = behind ?? null;
      }
      continue;
    }
    const before = fields[kind];
    const code = kind === "?" ? "??" : rest[0];
    if (!code || (kind !== "?" && !before)) continue;
    const path = rest.slice(before ? before - 1 : 0).join(" ");
    // v2 marks an unchanged side with "."; the window reads v1's space.
    out.changes.push({
      code: code.replaceAll(".", " "),
      path: (path.split("\t")[0] ?? "").replace(/^"+|"+$/g, ""),
    });
  }
  // An upstream that's gone from the remote has no counts: treat it as none, as `@{u}` does.
  if (out.ahead === null) out.upstream = null;
  if (out.branch === "(detached)") out.branch = commit.slice(0, 7);
  return out;
}

/** `git diff --numstat` as path → lines added and removed; "-" (a binary file) reads as null. */
export function parseNumstat(text: string): Map<string, { added: number | null; removed: number | null }> {
  const number = (field: string) => (/^\d+$/.test(field) ? Number(field) : null);
  return new Map(
    linesOf(text).flatMap((line) => {
      const [added, removed, ...path] = line.split("\t");
      if (added === undefined || removed === undefined || path.length === 0) return [];
      return [[path.join("\t"), { added: number(added), removed: number(removed) }] as const];
    }),
  );
}

/** `git diff` output as path → that file's hunks, its header lines dropped and long ones cut. */
export function splitPatch(patch: string): Map<string, string> {
  const files = new Map<string, string>();
  for (const part of patch.split("\ndiff --git ")) {
    const lines = linesOf(part);
    const start = lines.findIndex((line) => line.startsWith("@@"));
    if (start < 0) continue;
    // git ends a path holding spaces with a tab on these lines.
    const named = (prefix: string) =>
      lines
        .slice(0, start)
        .find((line) => line.startsWith(prefix))
        ?.slice(prefix.length)
        .replace(/\t+$/, "");
    const path = named("+++ b/") ?? named("--- a/");
    if (path === undefined) continue;
    const hunks = lines.slice(start);
    const rest = hunks.length - MAX_DIFF_LINES;
    files.set(path, hunks.slice(0, MAX_DIFF_LINES).join("\n") + (rest > 0 ? `\n… ${rest} more lines` : ""));
  }
  return files;
}

/** The owner and repo name of a remote URL: https://github.com/owner/repo, git@github.com:owner/repo.git,
 *  ssh://host/owner/repo. The name is null when the URL stops at the owner. */
export function remoteOf(url: string): { owner: string; repo: string | null } | null {
  const rest = url.includes("://") ? url.slice(url.indexOf("://") + 3) : url;
  // scp-like `git@host:owner/repo`; a `host:port/` URL has digits before the slash instead.
  const scp = /^[^:]*:(?!\d*(\/|$))(.*)$/s.exec(rest);
  const path = scp ? (scp[2] ?? "") : rest.includes("/") ? rest.slice(rest.indexOf("/") + 1) : "";
  const [owner, name] = path.replace(/^\/+/, "").split("/");
  if (!owner || !path.includes("/")) return null;
  return { owner, repo: name?.replace(/(\.git)+$/, "") || null };
}

/** The web page of a remote URL: git@github.com:owner/repo.git and ssh://git@host/owner/repo become
 *  https://host/owner/repo; an http(s) URL keeps its scheme and port. Null for local paths and other schemes. */
export function webUrlOf(remote: string): string | null {
  const url = remote
    .trim()
    .replace(/\/+$/, "")
    .replace(/(\.git)+$/, "");
  const full = /^([a-z+]+):\/\/(?:[^/]*@)?([^/@]+)\/+(.+)$/i.exec(url);
  // Without a scheme it's scp-like `git@host:owner/repo`; a one-letter "host" is a Windows drive.
  const scp = url.includes("://") ? null : /^(?:[^/\\:]*@)?([^/\\:@]{2,}):\/*(.+)$/.exec(url);
  const [scheme, host, path] = full ? [full[1], full[2], full[3]] : ["ssh", scp?.[1], scp?.[2]];
  if (!scheme || !host || !path?.includes("/")) return null;
  if (scheme === "http" || scheme === "https") return `${scheme}://${host}/${path}`;
  // An ssh port isn't the web server's.
  return scheme === "ssh" || scheme === "git" ? `https://${host.split(":")[0]}/${path}` : null;
}

// ── Public API ────────────────────────────
/** The repo of a project folder: the folder itself, or `game/` in a game home. Null for plain folders and suites. */
export function repoDir(project: string): string | null {
  return [project, join(project, "game")].find((dir) => existsSync(join(dir, ".git"))) ?? null;
}

/** The web page of the repo's `origin`, or null without one. */
export async function webUrl(repo: string): Promise<string | null> {
  const url = await git(repo, ["remote", "get-url", "origin"]);
  return url ? webUrlOf(url) : null;
}

/** Fast-forwards the repo to its upstream branch with `git pull --ff-only` and returns how many commits came in. Never
 *  merges: git refuses when local changes would be overwritten or the branches have split, and its reason comes back.
 *  It first checks the remote answers within `limit` ms, so an unreachable one fails fast instead of hanging. */
export async function pull(repo: string, limit = REACH_MS): Promise<number> {
  const upstream = await git(repo, ["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"]);
  if (!upstream) throw new Error("This branch doesn't track a remote branch, so there's nothing to pull from.");
  await reach(repo, limit);
  const before = await git(repo, ["rev-parse", "HEAD"]);
  await run(repo, ["pull", "--ff-only", "--quiet"]).catch((error: Error) => {
    throw new Error(reasonOf(error.message));
  });
  const after = await git(repo, ["rev-parse", "HEAD"]);
  if (!before || !after || before === after) return 0;
  return (await count(repo, [`${before}..${after}`])) ?? 1;
}

/** The status of one repo, or null when git can't read it. */
export async function status(repo: string): Promise<GitStatus | null> {
  const [state, url] = await Promise.all([porcelain(repo), git(repo, ["remote", "get-url", "origin"])]);
  if (!state) return null;
  const remote = url ? remoteOf(url) : null;
  return {
    branch: state.branch,
    uncommitted: state.changes.length,
    unpushed: state.ahead,
    behind: state.behind,
    owner: remote?.owner ?? null,
    repo: remote?.repo ?? null,
  };
}

/** The status of every repo among `projects` (path and folder), read a few at a time. Plain folders are left out. */
export async function statuses(projects: { path: string; folder: string }[]): Promise<GitStatuses> {
  const found = await pool(projects, PARALLEL, async ({ path, folder }) => {
    const repo = repoDir(folder);
    return [path, repo && (await status(repo))] as const;
  });
  return Object.fromEntries(found.filter((entry): entry is [string, GitStatus] => entry[1] !== null));
}

/** A repo's overview, without diffs or commits, or null when git can't read it. Reads only: no fetch. */
export async function overview(repo: string): Promise<GitOverview | null> {
  const [state, commits] = await Promise.all([porcelain(repo), count(repo, ["HEAD"])]);
  if (!state) return null;
  const { branch, upstream, behind, changes } = state;
  const unpushed = state.ahead ?? (await count(repo, ["HEAD", "--not", "--remotes"])) ?? 0;
  return { branch, upstream, behind, unpushed, changes, commits: commits ?? 0 };
}

/** The diffs of these uncommitted files (paths as `overview` gives them), one per path, in the same order. */
export async function diffs(repo: string, paths: string[]): Promise<FileDiff[]> {
  if (paths.length === 0) return [];
  const diff = (...extra: string[]) =>
    gitRaw(repo, [
      ...["--literal-pathspecs", "-c", "core.quotepath=false", "diff", "HEAD"],
      ...["--no-renames", "--no-color", "--no-ext-diff", ...extra, "--", ...paths],
    ]);
  const [numbers, patch] = await Promise.all([diff("--numstat"), diff()]);
  const counts = parseNumstat(numbers ?? "");
  const patches = splitPatch(patch ?? "");
  return paths.map((path) => ({
    path,
    added: counts.get(path)?.added ?? null,
    removed: counts.get(path)?.removed ?? null,
    diff: patches.get(path) ?? null,
  }));
}

/** Up to `limit` commits of the branch, newest first, after skipping the newest `skip`. */
export async function commits(repo: string, skip: number, limit: number): Promise<Commit[]> {
  // One commit per line, fields split by the unit separator (subjects can't hold it).
  const format = "--format=%H%x1f%h%x1f%an%x1f%aI%x1f%s";
  const [unpushed, log] = await Promise.all([
    unpushedCommits(repo),
    git(repo, ["log", `--skip=${skip}`, `-n${limit}`, format]),
  ]);
  return linesOf(log ?? "").flatMap((line) => {
    const [hash, short, author, date, ...subject] = line.split("\x1f");
    if (!hash || !short || author === undefined || !date) return [];
    return [{ hash, short, subject: subject.join("\x1f"), author, date, unpushed: unpushed.has(hash) }];
  });
}
