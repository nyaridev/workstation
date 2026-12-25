import { existsSync, symlinkSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { NewEntry } from "../../../shared/types";
import { tempFolder } from "../testing";
import { readFiles, register, setTags } from "./registry";

/** A file in the hand-written style, with a key the app doesn't know. */
const SAMPLE = `{
  "name": "Fish Dive",
  "kind": "game",
  "stack": ["Roblox", "ume"],
  "owner": null,
  "status": "planning",
  "description": "Dive deeper, catch rarer fish.",
  "tags": ["roblox"],
  "color": "teal",
  "milestones": [
    {
      "name": "M1",
      "done": false
    }
  ]
}
`;

const entry = (path: string, change: Partial<NewEntry> = {}): NewEntry => ({
  name: "Rename",
  path,
  kind: "tool",
  stack: ["Rust"],
  owner: "local",
  status: "prototyping",
  description: "Renames files.",
  tags: ["cli"],
  ...change,
});

describe("readFiles", () => {
  it("finds files a few levels deep and reads them", () => {
    const temp = tempFolder();
    temp.file("games/roblox/fish-dive/.workstation", SAMPLE);
    temp.file("frameworks/ume/group/inner/.workstation", "{}");
    temp.file("archive/frameworks/ume/group/old/.workstation", "{}");
    temp.file("frameworks/ume/group/inner/deeper/.workstation", "{}");
    temp.file("tools/rename/.git/HEAD", "");
    temp.file("tools/rename/docs/.workstation", "{}");
    temp.file("_meta/templates/x/.workstation", "{}");
    temp.file("apps/web/site/node_modules/x/.workstation", "{}");
    temp.file("ideas/broken/.workstation", "{ nope");
    temp.file("ideas/wrong/.workstation", '{ "tags": "roblox" }');
    temp.file(".workstation", "{}");

    const { entries, broken } = readFiles(temp.path);
    expect(entries.map((e) => e.path)).toEqual([
      "archive/frameworks/ume/group/old/",
      "frameworks/ume/group/inner/",
      "games/roblox/fish-dive/",
    ]);
    expect(entries[2]).toMatchObject({ name: "Fish Dive", owner: null, notes: null, tags: ["roblox"] });
    expect(broken.map((b) => b.path)).toEqual(["ideas/broken/", "ideas/wrong/"]);
    expect(broken[0]?.reason).toMatch(/^can't be read: .* line 1/);
    expect(broken[1]?.reason).toBe('can\'t be read: "tags" must be a list of text');
  });
});

describe("register", () => {
  it("writes the file in key order, without a path", () => {
    const temp = tempFolder();
    temp.dir("tools/rename");
    register(temp.path, entry(process.platform === "win32" ? "tools\\rename" : "tools/rename"));
    expect(temp.read("tools/rename/.workstation")).toBe(`{
  "name": "Rename",
  "kind": "tool",
  "stack": ["Rust"],
  "owner": "local",
  "status": "prototyping",
  "description": "Renames files.",
  "tags": ["cli"]
}
`);
    expect(readFiles(temp.path).entries[0]?.path).toBe("tools/rename/");
  });

  it("refuses bad entries and writes nothing", () => {
    const temp = tempFolder();
    temp.dir("tools/rename");
    temp.file("tools/zeta/.workstation", SAMPLE);
    const refuses = (bad: NewEntry, why: string) => expect(() => register(temp.path, bad), why).toThrow();
    refuses(entry("tools/missing/"), "no folder");
    refuses(entry("../outside/"), "outside the workstation");
    refuses(entry(""), "the workstation itself");
    refuses(entry("tools/zeta/"), "already has one");
    refuses(entry("tools/rename/", { kind: "thing" }), "unknown kind");
    refuses(entry("tools/rename/", { status: "someday" }), "unknown status");
    refuses(entry("tools/rename/", { description: " " }), "no description");
    refuses(entry("tools/rename/", { tags: ["Co Op"] }), "bad tag");
    expect(existsSync(temp.at("tools/rename/.workstation"))).toBe(false);
    expect(temp.read("tools/zeta/.workstation")).toBe(SAMPLE);
  });
});

describe("setTags", () => {
  it("keeps the rest of the file byte for byte", () => {
    const temp = tempFolder();
    temp.file("games/roblox/fish-dive/.workstation", SAMPLE);
    setTags(temp.path, "games/roblox/fish-dive/", ["roblox"]);
    expect(temp.read("games/roblox/fish-dive/.workstation")).toBe(SAMPLE);
    setTags(temp.path, "games/roblox/fish-dive", ["co-op", "web"]);
    expect(temp.read("games/roblox/fish-dive/.workstation")).toBe(SAMPLE.replace('["roblox"]', '["co-op", "web"]'));
  });

  it("needs a readable file of the project's own", () => {
    const temp = tempFolder();
    temp.dir("tools/none");
    temp.file("tools/broken/.workstation", "{ nope");
    temp.file("elsewhere/.workstation", SAMPLE);
    symlinkSync(temp.at("elsewhere"), temp.at("tools/linked"), "junction");
    for (const path of ["tools/none/", "tools/broken/", "tools/linked/", "../elsewhere/"])
      expect(() => setTags(temp.path, path, []), path).toThrow();
    expect(temp.read("tools/broken/.workstation")).toBe("{ nope");
    expect(temp.read("elsewhere/.workstation")).toBe(SAMPLE);
  });
});
