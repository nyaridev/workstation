// Fake bridge: stands in for the main process in a plain browser (`pnpm dev`), with made-up projects. Flags in the URL
// show other states: `?empty` for the first-run screen, `?broken` for an unreadable .workstation, `?update` for a newer
// release (`?update=downloading` while it downloads, `?update=error` for a failed check), `?native` for the system title
// bar, `?mac` for macOS (its overlay frame, words and updates by hand).

import { type Bridge, type Commands, type Events, NOT_A_WORKSTATION } from "../../shared/contract";
import type { GitStatus, Listing, Settings, UpdateStatus } from "../../shared/types";
import { fakeProjects } from "./fakeProjects";

// ── Constants ─────────────────────────────
const FLAGS = new URLSearchParams(location.search);
const NATIVE = FLAGS.has("native");
const MAC = FLAGS.has("mac");
const UPDATE = FLAGS.get("update");
const DAY = 24 * 60 * 60 * 1000;

const git = (change: Partial<GitStatus>): GitStatus => ({
  branch: "main",
  uncommitted: 0,
  unpushed: 0,
  behind: 0,
  owner: null,
  repo: null,
  ...change,
});
const STATUSES = {
  "apps/desktop/workstation/": git({ uncommitted: 4, unpushed: 2, owner: "nyaridev", repo: "workstation" }),
  "games/roblox/fish-dive/": git({ owner: "nari-games", repo: "fish-dive" }),
  "tools/rename/": git({
    ...{ branch: "feature/batch", uncommitted: 1, unpushed: null, behind: null },
    ...{ owner: "nyaridev", repo: "rename" },
  }),
  "frameworks/kit/kit-core/": git({ owner: "nyaridev", repo: "kit-core" }),
  "frameworks/kit/kit-ui/": git({ uncommitted: 3, unpushed: 1, behind: 4, owner: "nyaridev", repo: "kit-ui" }),
  // A game home reads as its game/ repo, as the real one reports it.
  "games/godot/swamp/": git({ unpushed: 2 }),
  "games/godot/swamp/game/": git({ unpushed: 2 }),
  "games/godot/swamp/wiki/": git({ uncommitted: 5, behind: 2, owner: "nari-games", repo: "swamp-wiki" }),
};

// Enough files and commits that both lists page.
const COMMITS = 45;
const CHANGES = [
  { code: " M", path: "src/app/App.tsx" },
  { code: "??", path: "docs/notes.md" },
  ...Array.from({ length: 22 }, (_, i) => ({ code: "??", path: `assets/tiles/tile-${i + 1}.png` })),
];
const SUBJECTS = ["Open a git overview from a repo's row", "Totals for homes and suites", "Suites open to their repos"];
const DIFF = `@@ -12,4 +12,5 @@ export function App() {
   const [view, setView] = useState("home");
-  const drag = frame === "custom";
+  const drag = frame !== "native";
+  const mac = frame === "overlay";
   return (`;

// ── State ─────────────────────────────────
let projects = fakeProjects;
let listing: Listing = FLAGS.has("empty")
  ? { workstations: [], open: null }
  : {
      workstations: [
        { name: "WORKSTATION", root: "C:/path/to/WORKSTATION", available: true },
        { name: "work", root: "D:/work", available: false },
      ],
      open: "C:/path/to/WORKSTATION",
    };
let settings: Settings = {
  look: { theme: "system", nativeFrame: NATIVE, liquidBackground: true },
  preferences: { checkForUpdates: true, startWithSystem: false, closeToTray: true },
  filters: {},
  panelWidths: {},
};
let update: UpdateStatus = {
  current: "2.0.0",
  latest: UPDATE === null || UPDATE === "error" ? null : "2.1.0",
  step: UPDATE === "downloading" ? "downloading" : null,
  progress: UPDATE === "downloading" ? 0.4 : null,
  error: UPDATE === "error" ? "Couldn't check for updates: GitHub didn't answer." : null,
  canUpdate: true,
  byHand: MAC,
  checkedAt: Math.floor(Date.now() / 1000) - 600,
};
const updateHandlers = new Set<(status: UpdateStatus) => void>();

// ── Private helpers ───────────────────────
const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

function setUpdate(change: Partial<UpdateStatus>): UpdateStatus {
  update = { ...update, ...change };
  for (const handler of updateHandlers) handler(update);
  return update;
}

function addRoot(root: string): Listing {
  const name = root.split(/[\\/]/).filter(Boolean).pop() ?? root;
  const known = listing.workstations.some((w) => w.root === root);
  const workstations = known ? listing.workstations : [...listing.workstations, { name, root, available: true }];
  listing = { workstations, open: root };
  return listing;
}

// ── Answers ───────────────────────────────
const ANSWERS: {
  [K in keyof Commands]: (
    ...args: Parameters<Commands[K]>
  ) => ReturnType<Commands[K]> | Promise<ReturnType<Commands[K]>>;
} = {
  appInfo: () => ({
    version: update.current,
    os: MAC ? "macos" : "windows",
    frame: NATIVE ? "native" : MAC ? "overlay" : "custom",
  }),

  getSettings: () => settings,
  setLook: (look) => {
    settings = { ...settings, look };
    return settings;
  },
  setPreferences: (preferences) => {
    settings = { ...settings, preferences };
    return settings;
  },
  setFilters: () => {},
  setPanelWidth: () => {},

  pickFolder: () => window.prompt("Workstation folder", "C:/path/to/another"),
  listWorkstations: () => listing,
  addWorkstation: (root) => {
    // Only folders named like a workstation count as one, so the setup offer can be tried.
    if (!/workstation/i.test(root)) throw `${root} isn't a workstation: it ${NOT_A_WORKSTATION}.`;
    return addRoot(root);
  },
  setupWorkstation: (root) => ({ listing: addRoot(root), written: 108, skipped: 0 }),
  removeWorkstation: (root) => {
    const workstations = listing.workstations.filter((w) => w.root !== root);
    listing = { workstations, open: listing.open === root ? (workstations[0]?.root ?? null) : listing.open };
    return listing;
  },
  openWorkstation: (root) => {
    listing = { ...listing, open: root };
    return listing;
  },

  scanWorkstation: () => ({
    projects,
    errors: FLAGS.has("broken")
      ? ["games/godot/swamp/.workstation can't be read: Expected ',' or '}' after property value at line 3 column 5"]
      : [],
  }),
  // A different day for each project, so the order differs from the names'.
  lastEdited: (_root, paths) => {
    const now = Math.floor(Date.now() / 1000);
    return Object.fromEntries(paths.map((path, i) => [path, now - ((i * 7) % paths.length) * 86_400]));
  },
  guessStack: () => ["Rust"],
  registerProject: (_root, entry) => {
    if (!entry.description.trim()) throw "A project needs a name and a one-sentence description.";
    projects = projects.map((p) => (p.path === entry.path ? { ...p, ...entry, registered: true } : p));
  },
  setTags: (_root, path, tags) => {
    projects = projects.map((p) => (p.path === path ? { ...p, tags } : p));
  },
  openFolder: (root, path) => window.alert(`Would open ${root}/${path}`),

  gitStatus: () => STATUSES,
  gitOverview: () => ({
    branch: "main",
    upstream: "origin/main",
    behind: 1,
    unpushed: 2,
    changes: CHANGES,
    commits: COMMITS,
  }),
  gitDiffs: (_root, _path, files) =>
    files.map((path) =>
      path === "src/app/App.tsx"
        ? { path, added: 2, removed: 1, diff: DIFF }
        : { path, added: null, removed: null, diff: null },
    ),
  gitCommits: (_root, _path, skip, limit) =>
    Array.from({ length: Math.max(0, Math.min(limit, COMMITS - skip)) }, (_, i) => {
      const n = skip + i;
      return {
        hash: `${n}`.padStart(40, "a"),
        short: `${n}`.padStart(7, "a"),
        subject: SUBJECTS[n % SUBJECTS.length] ?? "",
        author: "Nari",
        date: new Date(Date.now() - n * DAY).toISOString(),
        unpushed: n < 2,
      };
    }),
  gitPull: async (_root, path) => {
    await wait(700);
    return path.includes("fish-dive") ? 0 : 3;
  },
  openRepoPage: (_root, path) => window.alert(`Would open the page of ${path}`),

  updateStatus: () => update,
  checkForUpdate: async () => {
    setUpdate({ step: "checking", error: null });
    await wait(800);
    return setUpdate({ step: null, checkedAt: Math.floor(Date.now() / 1000) });
  },
  installUpdate: async () => {
    if (update.byHand) return window.alert("Would open the releases page");
    for (let percent = 0; percent <= 100; percent += 10) {
      setUpdate({ step: "downloading", progress: percent / 100 });
      await wait(200);
    }
    setUpdate({ step: "installing", progress: null });
    await wait(800);
    setUpdate({ current: update.latest ?? update.current, latest: null, step: null });
  },

  minimizeWindow: () => {},
  toggleMaximizeWindow: () => {},
  closeWindow: () => {},
  isMaximized: () => false,
};

// ── Public API ────────────────────────────
/** Answers every command from memory. */
export const fakeBridge: Bridge = {
  async call(command, ...args) {
    try {
      return { value: await ANSWERS[command](...args) };
    } catch (error) {
      return { error: String(error) };
    }
  },
  on<K extends keyof Events>(event: K, handler: (payload: Events[K]) => void) {
    if (event !== "update-changed") return () => {};
    const listener = handler as (status: UpdateStatus) => void;
    updateHandlers.add(listener);
    return () => void updateHandlers.delete(listener);
  },
};
