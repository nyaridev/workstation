import { expect, it, onTestFinished, vi } from "vitest";
import { tempFolder } from "./testing";
import { SETTLE, watch } from "./watch";

const quiet = () => new Promise((resolve) => setTimeout(resolve, SETTLE * 3));

it("reports new projects but not work inside them", { timeout: 20_000 }, async () => {
  const temp = tempFolder();
  temp.dir("games/roblox/fish-dive");
  const changed = vi.fn();
  const stop = watch(temp.path, changed);
  onTestFinished(stop);
  // Some systems still report the folders made just before watching began: let those settle first.
  await quiet();
  changed.mockClear();

  temp.file("games/roblox/fish-dive/game/src/main.lua", "print('hi')");
  temp.dir("games/roblox/fish-dive/node_modules/pkg");
  await quiet();
  expect(changed, "work inside a project").not.toHaveBeenCalled();

  temp.dir("games/roblox/sky-race");
  await vi.waitFor(() => expect(changed, "a new game").toHaveBeenCalledTimes(1), 3000);

  temp.file("games/roblox/fish-dive/.workstation", "{}");
  await vi.waitFor(() => expect(changed, "a new .workstation").toHaveBeenCalledTimes(2), 3000);

  temp.file("games/roblox/fish-dive/.workstation", '{ "name": "Fish Dive" }');
  await vi.waitFor(() => expect(changed, "an edited .workstation").toHaveBeenCalledTimes(3), 3000);

  temp.dir("tools/late");
  stop();
  await quiet();
  expect(changed, "stopped").toHaveBeenCalledTimes(3);
});
