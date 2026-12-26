import { describe, expect, it } from "vitest";
import type { TagCount } from "./filter";
import { tagSections } from "./tagSections";

// Most used first, as tagCounts gives them: nine, then three used once.
const tags: TagCount[] = [
  ...["roblox", "ume", "godot", "rust", "web", "ui", "rng", "steam", "forge"].map((tag, i): TagCount => [tag, 20 - i]),
  ...["wiki", "2d", "pixel-art"].map((tag): TagCount => [tag, 1]),
];
const names = (typed: string) => tagSections(tags, typed).map((s) => [s.title, s.tags.map(([tag]) => tag)]);

describe("tagSections", () => {
  it("leads with the most used, then the rest from A to Z", () => {
    expect(names("")).toEqual([
      ["Most used", ["roblox", "ume", "godot", "rust", "web", "ui", "rng", "steam", "forge"]],
      ["Everything else", ["2d", "pixel-art", "wiki"]],
    ]);
  });

  it("shows only what matches once something is typed, and no empty section", () => {
    expect(names("ui")).toEqual([["Matches", ["ui"]]]);
    expect(names("w")).toEqual([["Matches", ["web", "wiki"]]]);
    expect(names("nothing-like-it")).toEqual([]);
    expect(tagSections([], "")).toEqual([]);
  });
});
