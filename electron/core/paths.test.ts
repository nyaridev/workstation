import { symlinkSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { compareForm, folderOf, partsOf, safe } from "./paths";
import { tempFolder } from "./testing";

describe("compareForm", () => {
  it("follows each system's rule", () => {
    expect(compareForm("C:/Path/To/WS/", "win32")).toBe(compareForm("c:\\path\\to\\ws", "win32"));
    expect(compareForm("/Users/x/WS/", "darwin")).toBe(compareForm("/users/x/ws", "darwin"));
    expect(compareForm("/a\\b", "darwin"), "\\ is a name character").not.toBe(compareForm("/a/b", "darwin"));
    expect(compareForm("/home/x/ws/", "linux")).toBe(compareForm("/home/x/ws", "linux"));
    expect(compareForm("/home/x/WS", "linux"), "Linux keeps case").not.toBe(compareForm("/home/x/ws", "linux"));
  });
});

describe("partsOf", () => {
  it("refuses whatever could leave the root", () => {
    expect(partsOf("tools\\rename", "win32")).toEqual(["tools", "rename"]);
    expect(partsOf("tools/rename/", "linux")).toEqual(["tools", "rename"]);
    for (const path of ["../x", "a/../../x", "/etc", "C:/Windows", "a/b:stream", "\\\\server\\share"])
      expect(partsOf(path, "win32"), path).toBeNull();
    expect(partsOf("/etc", "linux")).toBeNull();
  });
});

describe("folderOf", () => {
  it("stays inside the workstation", () => {
    const temp = tempFolder();
    temp.dir("tools/rename");
    temp.file("tools/readme.md", "");
    expect(folderOf(temp.path, "tools/rename/")).toBe(temp.at("tools/rename/"));
    for (const path of ["tools/readme.md", "tools/missing/", "../", "C:/Windows/"])
      expect(() => folderOf(temp.path, path), path).toThrow();
  });

  it("never goes through a link", () => {
    const temp = tempFolder();
    temp.dir("elsewhere/inner");
    temp.dir("ws");
    // A junction on Windows, which needs no special rights; a symlink elsewhere.
    symlinkSync(temp.at("elsewhere"), temp.at("ws/tools"), "junction");
    expect(safe(temp.at("ws"), "tools")).toBe(false);
    expect(() => folderOf(temp.at("ws"), "tools/inner")).toThrow();
  });
});
