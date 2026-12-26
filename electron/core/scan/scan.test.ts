import { utimesSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { tempFolder } from "../testing";
import { guessStack, lastEdited, scan } from ".";

const flags = (root: string) => scan(root).projects.map((p) => [p.path, p.registered]);

describe("scan", () => {
  it("merges files and places, and flags folders without a file", () => {
    const temp = tempFolder();
    temp.file(
      "games/roblox/fish-dive/.workstation",
      '{ "name": "Fish Dive", "kind": "game", "tags": ["roblox"], "status": "planning" }',
    );
    temp.dir("tools/rename");
    temp.file("sandbox/kept/.workstation", '{ "name": "Kept", "kind": "tool" }');
    expect(flags(temp.path)).toEqual([
      ["games/roblox/fish-dive/", true],
      ["sandbox/kept/", true],
      ["tools/rename/", false],
    ]);
    const { projects, errors } = scan(temp.path);
    expect(errors).toEqual([]);
    expect(projects[0]?.tags).toEqual(["roblox"]);
    expect(projects[2]).toEqual({
      path: "tools/rename/",
      name: "rename",
      kind: "tool",
      archived: false,
      stack: [],
      owner: null,
      status: "",
      description: "",
      tags: [],
      notes: null,
      registered: false,
      repo: false,
      folders: [],
      milestones: [],
    });
  });

  it("lists the important folders of homes and suites", () => {
    const temp = tempFolder();
    for (const repo of ["games/godot/swamp/game", "frameworks/kit/kit-core", "tools/rename"]) temp.dir(`${repo}/.git`);
    temp.dir("games/godot/swamp/builds");
    for (const file of [
      "games/godot/swamp/wiki/AGENTS.md",
      "games/godot/swamp/docs/README.md",
      "games/godot/swamp/.agents/README.md",
      "frameworks/kit/notes/README.md",
      "tools/rename/docs/README.md",
    ])
      temp.file(file, "");
    const { projects } = scan(temp.path);
    const project = (path: string) => projects.find((p) => p.path === path);
    expect(project("games/godot/swamp/")?.folders).toEqual([
      { path: "games/godot/swamp/docs/", name: "docs", repo: false },
      { path: "games/godot/swamp/game/", name: "game", repo: true },
      { path: "games/godot/swamp/wiki/", name: "wiki", repo: false },
    ]);
    expect(
      project("frameworks/kit/")?.folders.map((f) => f.name),
      "a suite's repos are projects",
    ).toEqual(["notes"]);
    expect(project("tools/rename/"), "a repo's own folders aren't listed").toMatchObject({ repo: true, folders: [] });
    expect(project("games/godot/swamp/")?.repo, "a game home's repo is game/").toBe(false);
  });

  it("reads milestones and skips bad ones", () => {
    const temp = tempFolder();
    temp.file(
      "tools/rename/.workstation",
      `{ "name": "Rename", "kind": "tool", "milestones": [
          { "name": "M1 Scaffold", "done": true, "description": " Repo, rules and CI. " },
          { "name": "M2 Batch rename", "track": " CLI ", "description": "" },
          { "done": true },
          "M3 as a bare string",
          { "name": "  ", "done": false }
        ] }`,
    );
    expect(scan(temp.path).projects[0]?.milestones).toEqual([
      { name: "M1 Scaffold", done: true, track: null, description: "Repo, rules and CI.", steps: [] },
      { name: "M2 Batch rename", done: false, track: "CLI", description: null, steps: [] },
    ]);
  });

  it("reads a milestone's steps, and calls it done when they all are", () => {
    const temp = tempFolder();
    temp.file(
      "tools/rename/.workstation",
      `{ "name": "Rename", "kind": "tool", "milestones": [
          { "name": "M1", "steps": [{ "name": "M1a", "done": true, "description": "Parser." }, { "name": "M1b", "done": true }] },
          { "name": "M2", "done": true, "steps": [{ "name": "M2a", "done": true }, { "done": true }, { "name": "M2b" }] },
          { "name": "M3", "done": true, "steps": "later" }
        ] }`,
    );
    const milestones = scan(temp.path).projects[0]?.milestones ?? [];
    expect(milestones.map((m) => [m.name, m.done, m.steps.map((s) => [s.name, s.done])])).toEqual([
      [
        "M1",
        true,
        [
          ["M1a", true],
          ["M1b", true],
        ],
      ],
      [
        "M2",
        false,
        [
          ["M2a", true],
          ["M2b", false],
        ],
      ],
      ["M3", true, []],
    ]);
    expect(milestones[0]?.steps[0]?.description).toBe("Parser.");
  });

  it("reports a broken file and still counts it", () => {
    const temp = tempFolder();
    temp.file("tools/rename/.workstation", "{ nope");
    temp.dir("tools/zeta");
    const { errors, projects } = scan(temp.path);
    expect(errors).toHaveLength(1);
    expect(errors[0]).toMatch(/^tools\/rename\/\.workstation can't be read/);
    expect(flags(temp.path)).toEqual([
      ["tools/rename/", true],
      ["tools/zeta/", false],
    ]);
    expect(projects[0]).toMatchObject({ name: "rename", kind: "tool" });
  });
});

describe("guessStack", () => {
  it("reads markers and package.json, in a home's game/ too", () => {
    const temp = tempFolder();
    temp.file("app/package.json", '{ "dependencies": { "react": "19" }, "devDependencies": { "vite": "8" } }');
    temp.file("app/tsconfig.json", "{}");
    temp.dir("app/src-tauri");
    expect(guessStack(temp.at("app"))).toEqual(["Tauri", "TypeScript", "React", "Vite"]);
    temp.file("home/game/default.project.json", "{}");
    temp.file("home/game/ume.yaml", "");
    expect(guessStack(temp.at("home"))).toEqual(["Roblox", "ume"]);
    expect(guessStack(temp.dir("empty"))).toEqual([]);
  });
});

describe("lastEdited", () => {
  it("takes the newest file outside dependency folders", async () => {
    const temp = tempFolder();
    const edit = (path: string, seconds: number) => utimesSync(temp.file(path, "x"), seconds, seconds);
    edit("tool/README.md", 1000);
    edit("tool/src/deep/main.rs", 2000);
    edit("tool/node_modules/pkg/index.js", 9000);
    edit("tool/target/debug/tool.exe", 9000);
    edit("other/notes.md", 500);
    temp.dir("empty");
    const worker = join(import.meta.dirname, "edited-worker.ts");
    const found = await lastEdited(temp.path, ["tool/", "other/", "empty/", "../out/"], worker);
    expect(found).toEqual({ "tool/": 2000, "other/": 500 });
    expect(await lastEdited(temp.path, [], worker)).toEqual({});
  });
});
