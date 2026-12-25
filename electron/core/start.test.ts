import { existsSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { autostartFile, planStart, takeInstallerChoice } from "./start";
import { tempFolder } from "./testing";

describe("planStart", () => {
  it("lets the installer's choice win", () => {
    expect(planStart(false, true)).toEqual({ on: true, save: true, sync: true });
    expect(planStart(true, false)).toEqual({ on: false, save: true, sync: true });
  });

  it("otherwise only puts back an entry the preference wants", () => {
    expect(planStart(true, null)).toEqual({ on: true, save: false, sync: true });
    expect(planStart(false, null)).toEqual({ on: false, save: false, sync: false });
  });
});

describe("takeInstallerChoice", () => {
  it("reads the choice once", () => {
    const temp = tempFolder();
    expect(takeInstallerChoice(temp.path)).toBeNull();
    temp.file("start-with-system", "1");
    expect(takeInstallerChoice(temp.path)).toBe(true);
    expect(existsSync(temp.at("start-with-system"))).toBe(false);
    expect(takeInstallerChoice(temp.path)).toBeNull();
    temp.file("start-with-system", "0\r\n");
    expect(takeInstallerChoice(temp.path)).toBe(false);
  });
});

it("quotes the program in Linux's autostart file", () => {
  expect(autostartFile('/opt/My "Apps"/100%/workstation')).toContain(
    'Exec="/opt/My \\"Apps\\"/100%%/workstation" --minimized\n',
  );
});
