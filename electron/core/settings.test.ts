import { existsSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { load, setFilters, setLook, setPanelWidth, setPreferences } from "./settings";
import { tempFolder } from "./testing";

const DEFAULTS = {
  look: { theme: "system", nativeFrame: false, liquidBackground: true },
  preferences: { checkForUpdates: true, startWithSystem: false, closeToTray: true },
  filters: {},
  panelWidths: {},
};
const LOOK = { theme: "dark", nativeFrame: true, liquidBackground: false } as const;

describe("settings", () => {
  it("gives the defaults when there's no file or it can't be read", () => {
    const temp = tempFolder();
    expect(load(temp.path)).toEqual(DEFAULTS);
    for (const text of ["{ not json", "[]", "null"]) {
      temp.file("settings.json", text);
      expect(load(temp.path), text).toEqual(DEFAULTS);
    }
  });

  it("gives a missing or wrong field its default and drops unknown ones", () => {
    const temp = tempFolder();
    temp.file(
      "settings.json",
      JSON.stringify({
        look: { theme: "sepia", nativeFrame: true, glow: 3 },
        preferences: { checkForUpdates: false, closeToTray: "yes" },
        panelWidths: { history: 640, milestones: "wide" },
      }),
    );
    expect(load(temp.path)).toEqual({
      look: { theme: "system", nativeFrame: true, liquidBackground: true },
      preferences: { checkForUpdates: false, startWithSystem: false, closeToTray: true },
      filters: {},
      panelWidths: { history: 640 },
    });
  });

  it("saves the look and the preferences without touching the other", () => {
    const temp = tempFolder();
    const config = temp.at("config");
    expect(setLook(config, LOOK).look).toEqual(LOOK);
    const preferences = { checkForUpdates: false, startWithSystem: true, closeToTray: false };
    expect(setPreferences(config, preferences)).toEqual({ ...DEFAULTS, look: LOOK, preferences });
    expect(load(config)).toEqual({ ...DEFAULTS, look: LOOK, preferences });
    expect(existsSync(temp.at("config/settings.json.tmp"))).toBe(false);
  });

  it("keeps each workstation's filters", () => {
    const { path } = tempFolder();
    setLook(path, LOOK);
    setFilters(path, "D:/one", { sort: "edited", tags: ["game"] });
    setFilters(path, "D:/two", { sort: "name" });
    setFilters(path, "D:/one", { sort: "name" });
    expect(load(path)).toEqual({
      ...DEFAULTS,
      look: LOOK,
      filters: { "D:/one": { sort: "name" }, "D:/two": { sort: "name" } },
    });
  });

  it("saves and forgets panel widths", () => {
    const { path } = tempFolder();
    setPanelWidth(path, "history", 640);
    setPanelWidth(path, "milestones", 480);
    setPanelWidth(path, "history", null);
    expect(load(path).panelWidths).toEqual({ milestones: 480 });
  });
});
