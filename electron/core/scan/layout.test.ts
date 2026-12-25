import { describe, expect, it } from "vitest";
import { tempFolder } from "../testing";
import { affectsProjects, findProjects } from "./layout";

describe("affectsProjects", () => {
  it("counts what can alter the list", () => {
    expect(affectsProjects("tools/rename/.workstation", false), "an edit of a .workstation").toBe(true);
    for (const path of [
      "sandbox/kept/.workstation",
      "games",
      "games/roblox/fish-dive",
      "assets",
      "assets/packs/hats",
      "frameworks/ume/group/inner",
      "frameworks/ume/group/inner/.git",
      "archive/apps/web/old-site",
      "tools/rename/.git",
    ])
      expect(affectsProjects(path, true), path).toBe(true);
  });

  it("ignores the rest", () => {
    expect(affectsProjects("games/roblox/fish-dive", false), "a folder edit").toBe(false);
    for (const path of [
      "",
      "games/roblox/fish-dive/game/src/main.lua",
      "apps/desktop/prepkit/package.json",
      "apps/desktop/prepkit/node_modules",
      "tools/rename/.git/index",
      "games/roblox/node_modules/x",
      "sandbox/test",
      "_meta/scripts/scan.ps1",
      "assets/library/sfx",
      ".workstation",
      "_meta/templates/workstation-file/.workstation",
      "apps/web/site/node_modules/x/.workstation",
    ])
      expect(affectsProjects(path, true), path).toBe(false);
  });
});

describe("findProjects", () => {
  it("finds every place and skips the rest", () => {
    const temp = tempFolder();
    for (const dir of [
      "games/roblox/fish-dive/game",
      "games/godot/swamp/node_modules/x",
      "mods/minecraft/.hidden",
      "mods/minecraft/my-pack",
      "emulators/nostale/_game",
      "apps/desktop/prepkit/src",
      "apps/web/.cache",
      "tools/_dump",
      "tools/rename",
      "frameworks/agent-kit/.git",
      "frameworks/ume/.github-private/.git",
      "frameworks/ume/ume-gui/.git",
      "frameworks/ume/docs/notes",
      "frameworks/ume/group/inner/.git",
      "assets/packs/hats",
      "assets/library/sfx",
      "ideas/mining",
      "research/2026-10-loops",
      "external/someone/repo",
      "sandbox/test",
      "archive/apps/web/old-site",
      "archive/games/roblox/obby",
    ])
      temp.dir(dir);
    const found = findProjects(temp.path).map((f) => `${f.path} ${f.kind}${f.archived ? " archived" : ""}`);
    expect(found.sort()).toEqual([
      "apps/desktop/prepkit/ app",
      "archive/apps/web/old-site/ app archived",
      "archive/games/roblox/obby/ game archived",
      "assets/packs/hats/ asset-pack",
      "emulators/nostale/ emulator",
      "external/someone/repo/ external",
      "frameworks/agent-kit/ framework",
      "frameworks/ume/ suite",
      "frameworks/ume/.github-private/ framework",
      "frameworks/ume/group/inner/ framework",
      "frameworks/ume/ume-gui/ framework",
      "games/godot/swamp/ game",
      "games/roblox/fish-dive/ game",
      "ideas/mining/ idea",
      "mods/minecraft/ mod",
      "research/2026-10-loops/ research",
      "tools/rename/ tool",
    ]);
  });

  it("finds nothing in an empty folder", () => {
    expect(findProjects(tempFolder().path)).toEqual([]);
  });
});
