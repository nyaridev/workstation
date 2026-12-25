// useGitStatus: git status of the listed repos, read after every scan and whenever the window gets focus again
// (commits happen inside .git, which the watcher ignores on purpose).

import { useEffect, useState } from "react";
import type { GitStatuses, Project } from "../../../shared/types";
import { backend } from "../../lib/backend";

/** The git status of `projects` by path; empty until the first read finishes, and when git isn't available. */
export function useGitStatus(root: string, projects: Project[] | undefined) {
  const [statuses, setStatuses] = useState<GitStatuses>({});

  useEffect(() => {
    if (!projects) return;
    let current = true;
    // Repo folders inside homes (a game home's `game/`) get badges too.
    const paths = [
      ...projects.map((p) => p.path),
      ...projects.flatMap((p) => p.folders.filter((f) => f.repo).map((f) => f.path)),
    ];
    const load = () =>
      backend.gitStatus(root, paths).then(
        (result) => current && setStatuses(result),
        () => {},
      );
    void load();
    window.addEventListener("focus", load);
    return () => {
      current = false;
      window.removeEventListener("focus", load);
    };
  }, [root, projects]);

  return statuses;
}
