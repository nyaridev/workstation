import { renameSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { NOT_A_WORKSTATION } from "../../shared/contract";
import { tempFolder } from "./testing";
import { add, isWorkstation, list, listedRoot, open, remove } from "./workstations";

function fake() {
  const temp = tempFolder();
  const workstation = (name: string) => {
    temp.file(`${name}/.workstation`, '{"version":1}');
    return temp.at(name);
  };
  return { ...temp, config: temp.at("config"), workstation };
}

describe("workstations", () => {
  it("starts empty", () => {
    expect(list(fake().config)).toEqual({ workstations: [], open: null });
  });

  it("knows a workstation by its marker alone", () => {
    const temp = fake();
    expect(isWorkstation(temp.workstation("home"))).toBe(true);
    temp.file("bom/.workstation", '\uFEFF{ "version": 1 }');
    expect(isWorkstation(temp.at("bom")), "a byte order mark is fine").toBe(true);
    temp.file("project/.workstation", '{ "name": "Rename", "version": 1 }');
    temp.file("broken/.workstation", "{");
    for (const name of ["project", "broken", "missing"]) expect(isWorkstation(temp.at(name)), name).toBe(false);
  });

  it("refuses to add a plain folder, in the words the window looks for", () => {
    const temp = fake();
    expect(() => add(temp.config, temp.dir("plain"))).toThrow(NOT_A_WORKSTATION);
  });

  it("adds and opens, ignoring the same root spelled differently", () => {
    const temp = fake();
    const home = temp.workstation("Home");
    const work = temp.workstation("Work");
    add(temp.config, home);
    add(temp.config, work);
    const again = process.platform === "win32" ? `${home.toUpperCase()}\\` : `${home}/`;
    expect(add(temp.config, again)).toEqual({
      workstations: [
        { name: "Home", root: home, available: true },
        { name: "Work", root: work, available: true },
      ],
      open: home,
    });
    expect(listedRoot(temp.config, again)).toBe(home);
  });

  it("opens the first one left after a remove, and keeps the folder", () => {
    const temp = fake();
    const home = temp.workstation("home");
    const work = temp.workstation("work");
    add(temp.config, home);
    add(temp.config, work);
    const listing = remove(temp.config, work);
    expect(listing.workstations.map((w) => w.root)).toEqual([home]);
    expect(listing.open).toBe(home);
    expect(isWorkstation(work)).toBe(true);
  });

  it("opens only a listed root", () => {
    const temp = fake();
    const home = temp.workstation("home");
    const work = temp.workstation("work");
    add(temp.config, home);
    expect(() => open(temp.config, work)).toThrow();
    add(temp.config, work);
    expect(open(temp.config, home).open).toBe(home);
  });

  it("lists a missing folder as unavailable", () => {
    const temp = fake();
    const home = temp.workstation("home");
    add(temp.config, home);
    renameSync(temp.at("home/.workstation"), temp.at("home/held"));
    expect(list(temp.config).workstations[0]?.available).toBe(false);
  });

  it("reports a damaged list and leaves it alone", () => {
    const temp = fake();
    for (const text of ["{ not json", '{ "workstations": [{ "name": 1 }] }']) {
      temp.file("config/workstations.json", text);
      expect(() => add(temp.config, temp.workstation("home"))).toThrow("is damaged");
      expect(temp.read("config/workstations.json")).toBe(text);
    }
  });

  it("reads the list the Tauri versions saved", () => {
    const temp = fake();
    const home = temp.workstation("home");
    temp.file("config/workstations.json", JSON.stringify({ workstations: [{ name: "Mine", root: home }], open: home }));
    expect(list(temp.config)).toEqual({ workstations: [{ name: "Mine", root: home, available: true }], open: home });
  });
});
