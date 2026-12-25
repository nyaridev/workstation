// Watch: watches a workstation and reports once changes that can alter its project list have settled.

import { watch as watchFolder } from "node:fs";
import { affectsProjects } from "./scan";

/** How long changes must settle before the list rescans, in ms. */
export const SETTLE = 500;

/**
 * Watches `root` and calls `onChange` once per settled batch of changes that matter; returns a function that stops.
 * Throws when watching can't start. When the folder goes away (an unplugged drive), it reports once and stops.
 */
export function watch(root: string, onChange: () => void): () => void {
  let timer: NodeJS.Timeout | undefined;
  const settle = () => {
    clearTimeout(timer);
    timer = setTimeout(onChange, SETTLE);
  };
  const watcher = watchFolder(root, { recursive: true }, (event, name) => {
    // Without a name the system lost track of what changed (too much at once), so look again.
    if (name === null || affectsProjects(name, event === "rename")) settle();
  });
  watcher.on("error", () => {
    watcher.close();
    settle();
  });
  return () => {
    clearTimeout(timer);
    watcher.close();
  };
}
