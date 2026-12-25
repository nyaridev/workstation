import { existsSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { parseJson, saveFile } from "./files";
import { tempFolder } from "./testing";

describe("parseJson", () => {
  it("says where the text stops being JSON", () => {
    const reason = (text: string) => {
      try {
        parseJson(text);
      } catch (error) {
        return (error as Error).message;
      }
    };
    expect(reason("{ nope")).toMatch(/at line 1 column 3$/);
    expect(reason('{\n  "a": 1\n  "b": 2\n}')).toMatch(/at line 3 column 3$/);
    // The engine names no position for these two.
    expect(reason('{\n  "a": nope\n}')).toMatch(/^Unexpected token 'o' at line 2 column 9$/);
    expect(reason('{\n  "a": 1')).toMatch(/at line 2 column 9$/);
    expect(parseJson('{ "a": 1 }')).toEqual({ a: 1 });
  });
});

describe("saveFile", () => {
  it("leaves no temp file, and an exclusive save never runs over another", () => {
    const temp = tempFolder();
    saveFile(temp.at("config/a.json"), temp.at("config/a.json.tmp"), "one");
    expect(temp.read("config/a.json")).toBe("one");
    expect(existsSync(temp.at("config/a.json.tmp"))).toBe(false);
    temp.file("config/a.json.tmp", "someone else's");
    expect(() => saveFile(temp.at("config/a.json"), temp.at("config/a.json.tmp"), "two", true)).toThrow();
    expect(temp.read("config/a.json")).toBe("one");
    expect(temp.read("config/a.json.tmp")).toBe("someone else's");
  });
});
