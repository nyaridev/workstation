import { existsSync, readdirSync, readFileSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { kitFiles, realName, setup } from "./kit";
import { tempFolder } from "./testing";
import { isWorkstation } from "./workstations";

const REPO = join(import.meta.dirname, "../..");
const SOURCE = { kit: join(REPO, "kit"), format: join(REPO, "docs/workstation-file.md") };

describe("the kit", () => {
  it("maps stored names back", () => {
    expect(realName("dot-agents/rules/safety.md")).toBe(".agents/rules/safety.md");
    expect(realName("games/roblox/AGENTS.kit.md")).toBe("games/roblox/AGENTS.md");
    expect(realName("_meta/templates/mod/dot-gitignore")).toBe("_meta/templates/mod/.gitignore");
    expect(realName("dot-workstation")).toBe(".workstation");
  });

  it("is safe to ship", () => {
    for (const { path, source } of kitFiles(SOURCE)) {
      const stored = source.replaceAll("\\", "/").split("/").at(-1) ?? "";
      expect(stored.startsWith(".") || stored === "AGENTS.md", `${source} is stored under its real name`).toBe(false);
      expect(!path.includes("/knowledge/") || path.includes("/knowledge/kit/"), `${path}: private notes`).toBe(true);
      const text = readFileSync(source, "utf8");
      for (const personal of ["A:/", "A:\\", "//a/", "nyaridev", "nari-games"])
        expect(text.includes(personal), `${path} mentions ${personal}`).toBe(false);
    }
  });
});

describe("setup", () => {
  it("sets up a folder without overwriting", () => {
    const temp = tempFolder();
    temp.file("AGENTS.md", "mine");
    const first = setup(temp.path, SOURCE);
    expect(first.skipped).toEqual(["AGENTS.md"]);
    for (const path of [
      ".workstation",
      ".agents/rules/registry.md",
      ".configs/.cargo/config.toml",
      "_meta/docs/workstation-file.md",
      "games/AGENTS.md",
    ])
      expect(existsSync(temp.at(path)), path).toBe(true);
    expect(temp.read("AGENTS.md")).toBe("mine");
    expect(isWorkstation(temp.path)).toBe(true);
    expect(setup(temp.path, SOURCE).written).toEqual([]);
    expect(() => setup(temp.at("missing"), SOURCE)).toThrow();
  });

  it("refuses a project's folder before writing anything", () => {
    const temp = tempFolder();
    temp.file(".workstation", '{"name":"Local project"}');
    expect(() => setup(temp.path, SOURCE)).toThrow("project record");
    expect(readdirSync(temp.path)).toEqual([".workstation"]);
  });

  it("refuses to write through a link", () => {
    const temp = tempFolder();
    temp.dir("ws");
    temp.dir("elsewhere");
    symlinkSync(temp.at("elsewhere"), temp.at("ws/.agents"), "junction");
    expect(() => setup(temp.at("ws"), SOURCE)).toThrow("without links");
    expect(readdirSync(temp.at("elsewhere"))).toEqual([]);
    expect(readdirSync(temp.at("ws"))).toEqual([".agents"]);
  });
});
