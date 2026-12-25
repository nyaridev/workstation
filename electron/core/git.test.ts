import { describe, expect, it } from "vitest";
import {
  commits,
  diffs,
  git,
  MAX_DIFF_LINES,
  overview,
  parseNumstat,
  parsePorcelain,
  pull,
  remoteOf,
  repoDir,
  splitPatch,
  statuses,
  webUrlOf,
} from "./git";
import { tempFolder } from "./testing";

const hasGit = (await git(process.cwd(), ["--version"])) !== null;

/** A temp folder where git commands must work, and commits have an author. */
function repos() {
  const temp = tempFolder();
  const must = async (dir: string, ...args: string[]) => {
    const out = await git(temp.at(dir), args);
    if (out === null) throw new Error(`git ${args.join(" ")} failed`);
    return out;
  };
  const commit = async (dir: string, file: string, message = file) => {
    temp.file(`${dir}/${file}`, message);
    await must(dir, "add", file);
    await must(dir, "-c", "user.name=Tester", "-c", "user.email=t@example.com", "commit", "-qm", message);
  };
  const init = async (dir: string, ...args: string[]) => {
    temp.dir(dir);
    await must(dir, "init", "-q", "-b", "main", ...args);
    return temp.at(dir);
  };
  return { ...temp, must, commit, init };
}

describe("remotes", () => {
  it("reads the owner and name from any form", () => {
    const remote = (owner: string, repo: string | null) => ({ owner, repo });
    expect(remoteOf("https://github.com/nyaridev/prepkit.git")).toEqual(remote("nyaridev", "prepkit"));
    expect(remoteOf("git@github.com:nari-games/fish-dive.git")).toEqual(remote("nari-games", "fish-dive"));
    expect(remoteOf("ssh://git@github.com/ume-roblox/ume")).toEqual(remote("ume-roblox", "ume"));
    expect(remoteOf("https://git.example.com:8443/team/repo")).toEqual(remote("team", "repo"));
    expect(remoteOf("https://github.com/acme/")).toEqual(remote("acme", null));
    expect(remoteOf("https://github.com/")).toBeNull();
    expect(remoteOf("not a url")).toBeNull();
  });

  it("turns any form into its web page", () => {
    expect(webUrlOf("https://github.com/nyaridev/prepkit.git")).toBe("https://github.com/nyaridev/prepkit");
    expect(webUrlOf("git@github.com:nari-games/fish-dive.git")).toBe("https://github.com/nari-games/fish-dive");
    expect(webUrlOf("ssh://git@github.com:22/ume-roblox/ume")).toBe("https://github.com/ume-roblox/ume");
    expect(webUrlOf("https://user@git.example.com:8443/team/repo/")).toBe("https://git.example.com:8443/team/repo");
    for (const local of ["C:/repos/tool", "../tool.git", "file:///srv/tool.git", "javascript://x/a/b"])
      expect(webUrlOf(local), local).toBeNull();
  });
});

describe("parsers", () => {
  it("reads porcelain v2", () => {
    const text = [
      "# branch.oid 0123456789abcdef",
      "# branch.head main",
      "# branch.upstream origin/main",
      "# branch.ab +2 -3",
      "1 .M N... 100644 100644 100644 aaa bbb src/a file.rs",
      "2 R. N... 100644 100644 100644 aaa bbb R100 new name.rs\told name.rs",
      "u UU N... 100644 100644 100644 100644 aaa bbb ccc both.rs",
      "? notes/",
      "",
    ].join("\n");
    expect(parsePorcelain(text)).toEqual({
      branch: "main",
      upstream: "origin/main",
      ahead: 2,
      behind: 3,
      changes: [
        { code: " M", path: "src/a file.rs" },
        { code: "R ", path: "new name.rs" },
        { code: "UU", path: "both.rs" },
        { code: "??", path: "notes/" },
      ],
    });
    const detached = parsePorcelain("# branch.oid 0123456789abcdef\n# branch.head (detached)\n");
    expect(detached).toMatchObject({ branch: "0123456", upstream: null });
    const gone = parsePorcelain("# branch.oid 01234567\n# branch.head main\n# branch.upstream origin/old\n");
    expect(gone, "an upstream gone from the remote counts as none").toMatchObject({ upstream: null, ahead: null });
  });

  it("splits a patch by file and cuts long ones", () => {
    const long = Array.from({ length: MAX_DIFF_LINES + 5 }, (_, i) => `+line ${i}\n`).join("");
    const patch = [
      "diff --git a/a b c.txt b/a b c.txt\nindex 1..2 100644\n--- a/a b c.txt\t\n+++ b/a b c.txt\t\n@@ -1 +1 @@\n-old\n+new\n",
      "diff --git a/gone.txt b/gone.txt\ndeleted file mode 100644\n--- a/gone.txt\n+++ /dev/null\n@@ -1 +0,0 @@\n-bye\n",
      `diff --git a/big.txt b/big.txt\n--- /dev/null\n+++ b/big.txt\n@@ -0,0 +1,405 @@\n${long}`,
      "diff --git a/pic.png b/pic.png\nBinary files a/pic.png and b/pic.png differ\n",
    ].join("");
    const files = splitPatch(patch);
    expect(files.get("a b c.txt")).toBe("@@ -1 +1 @@\n-old\n+new");
    expect(files.get("gone.txt")).toBe("@@ -1 +0,0 @@\n-bye");
    expect(files.get("big.txt"), "the @@ line and 405 lines, cut at the limit").toMatch(/… 6 more lines$/);
    expect(files.has("pic.png"), "a binary file has no text diff").toBe(false);
    const counts = parseNumstat("2\t1\ta b.txt\n-\t-\tpic.png");
    expect(counts.get("a b.txt")).toEqual({ added: 2, removed: 1 });
    expect(counts.get("pic.png")).toEqual({ added: null, removed: null });
  });
});

it("finds the repo of a game home", () => {
  const temp = tempFolder();
  temp.dir("home/game/.git");
  temp.dir("tool/.git");
  expect(repoDir(temp.at("home"))).toBe(temp.at("home/game"));
  expect(repoDir(temp.at("tool"))).toBe(temp.at("tool"));
  expect(repoDir(temp.dir("plain"))).toBeNull();
});

describe.runIf(hasGit)("a real repo", () => {
  it("has a status, and a plain folder none", async () => {
    const temp = repos();
    await temp.init("tool");
    temp.file("tool/a.txt", "a");
    await temp.must("tool", "remote", "add", "origin", "https://github.com/acme/tool.git");
    const folders = ["tool", "plain"].map((name) => ({ path: `${name}/`, folder: temp.dir(name) }));
    expect(await statuses(folders)).toEqual({
      "tool/": { branch: "main", uncommitted: 1, unpushed: null, behind: null, owner: "acme", repo: "tool" },
    });
  });

  it("reads history and marks unpushed commits", async () => {
    const temp = repos();
    const remote = await temp.init("remote.git", "--bare");
    const repo = await temp.init("tool");
    await temp.commit("tool", "a.txt", "First");
    expect((await commits(repo, 0, 50))[0]?.unpushed, "no remote: nothing is pushed").toBe(true);
    await temp.must("tool", "remote", "add", "origin", remote);
    await temp.must("tool", "push", "-q", "-u", "origin", "main");
    await temp.commit("tool", "b.txt", "Second | with a pipe");
    temp.file("tool/a.txt", "Changed\nAnd added");
    temp.file("tool/new.txt", "x");

    expect(await overview(repo)).toEqual({
      branch: "main",
      upstream: "origin/main",
      behind: 0,
      unpushed: 1,
      changes: [
        { code: " M", path: "a.txt" },
        { code: "??", path: "new.txt" },
      ],
      commits: 2,
    });

    // Only the files asked for, in that order; an untracked one has no diff.
    const [fresh, changed] = await diffs(repo, ["new.txt", "a.txt"]);
    expect(fresh).toEqual({ path: "new.txt", added: null, removed: null, diff: null });
    expect(changed).toMatchObject({ path: "a.txt", added: 2, removed: 1 });
    expect(changed?.diff).toMatch(/^@@[\s\S]*-First[\s\S]*\+And added/);
    expect(await diffs(repo, [])).toEqual([]);

    const page = async (skip: number, limit: number) =>
      (await commits(repo, skip, limit)).map((c) => [c.subject, c.author, c.unpushed]);
    expect(await page(0, 1)).toEqual([["Second | with a pipe", "Tester", true]]);
    expect(await page(1, 5), "the next page").toEqual([["First", "Tester", false]]);
  });

  it("pulls by fast-forward only", { timeout: 20_000 }, async () => {
    const temp = repos();
    const remote = await temp.init("remote.git", "--bare");
    const here = await temp.init("here");
    await expect(pull(here), "no upstream").rejects.toThrow("nothing to pull from");
    await temp.commit("here", "a.txt");
    await temp.must("here", "remote", "add", "origin", remote);
    await temp.must("here", "push", "-q", "-u", "origin", "main");

    await temp.must(".", "clone", "-q", remote, "there");
    await temp.commit("there", "b.txt");
    await temp.commit("there", "c.txt");
    await temp.must("there", "push", "-q");
    expect(await pull(here)).toBe(2);
    expect(await pull(here), "already up to date").toBe(0);

    await temp.commit("there", "d.txt");
    await temp.must("there", "push", "-q");
    await temp.commit("here", "e.txt");
    await expect(pull(here), "split branches are never merged").rejects.toThrow();
    expect((await commits(here, 0, 10)).map((c) => c.subject)).not.toContain("d.txt");
  });

  it("gives up on a remote that never answers", { timeout: 20_000 }, async () => {
    const temp = repos();
    const here = await temp.init("here");
    await temp.commit("here", "a.txt");
    // A remote whose "server" waits on input forever, like a host that never answers.
    await temp.must("here", "config", "protocol.ext.allow", "always");
    await temp.must("here", "remote", "add", "origin", "ext::git cat-file --batch");
    await temp.must("here", "config", "branch.main.remote", "origin");
    await temp.must("here", "config", "branch.main.merge", "refs/heads/main");
    // As a clone has it from its last fetch.
    await temp.must("here", "update-ref", "refs/remotes/origin/main", "HEAD");
    const started = Date.now();
    await expect(pull(here, 1000)).rejects.toThrow("Couldn't reach the remote in 1 seconds");
    expect(Date.now() - started, "stopped at the limit").toBeLessThan(10_000);
  });
});
