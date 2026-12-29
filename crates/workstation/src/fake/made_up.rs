//! The made-up projects and their git statuses, covering every flag and a few kinds.

use std::collections::HashMap;

use workstation_core::cleanup::{Item, Warning};
use workstation_core::git::{Change, Commit, FileDiff, Overview, Status};
use workstation_core::scan::{Folder, Milestone, Project, Step, Track};

use crate::projects::filter::Statuses;

// ── Private helpers ───────────────────────
// `kind: name, status, owner`, a description, then `stack` and `tags` as comma-separated lists.
fn project(path: &str, [kind, name, status, owner]: [&str; 4], description: &str, stack: &str, tags: &str) -> Project {
    let list = |s: &str| s.split(", ").filter(|s| !s.is_empty()).map(String::from).collect();
    Project {
        path: path.into(),
        name: name.into(),
        kind: kind.into(),
        archived: path.starts_with("archive/"),
        stack: list(stack),
        owner: Some(owner.to_string()).filter(|owner| !owner.is_empty()),
        status: status.into(),
        description: description.into(),
        tags: list(tags),
        notes: None,
        registered: !status.is_empty(),
        repo: true,
        folders: Vec::new(),
        tracks: Vec::new(),
        problems: Vec::new(),
    }
}

// Each milestone as "name: what it covers", the first `done` of them done.
fn plan(done: usize, name: &str, description: &str, milestones: &[&str]) -> Track {
    let one = |(i, line): (usize, &&str)| {
        let (name, description) = line.split_once(": ").map_or((*line, None), |(name, d)| (name, Some(d.into())));
        Milestone { name: name.into(), done: i < done, description, steps: Vec::new() }
    };
    let milestones = milestones.iter().enumerate().map(one).collect();
    Track { name: name.into(), description: description.into(), milestones }
}

fn steps(done: usize, names: &[&str]) -> Vec<Step> {
    names.iter().enumerate().map(|(i, n)| Step { name: n.to_string(), done: i < done, description: None }).collect()
}

fn folder(path: &str, repo: bool) -> Folder {
    let name = path.trim_end_matches('/').rsplit('/').next().unwrap_or(path);
    Folder { path: path.into(), name: name.into(), repo }
}

// ── Public API ────────────────────────────
/// Six plans, each partly done.
pub fn many_plans() -> Vec<Track> {
    let steps = &["One", "Two", "Three", "Four"];
    let names = ["Server", "Rewrite", "Gui look", "Sound and music", "Level editor", "Release"];
    names.iter().enumerate().map(|(i, name)| plan(i % 4, name, "One of six plans.", steps)).collect()
}

/// A small made-up workstation, in the scan's order.
pub fn projects() -> Vec<Project> {
    let workstation = Project {
        tracks: vec![plan(
            3,
            "App",
            "The window that lists every project.",
            &[
                "M15 Settings tabs: Workstations and App, each a tab.",
                "M16 Tray and autostart: start with the system, close to the tray.",
                "M17 Installers: Windows, macOS and Linux from GitHub Actions.",
                "M18 Release v1.0.0: check everything by hand, then ship.",
            ],
        )],
        ..project(
            "apps/desktop/workstation/",
            ["app", "Workstation", "prototyping", "nyaridev"],
            "Overseer for WORKSTATION folders.",
            "Electron, React",
            "desktop, workstation",
        )
    };
    let kit = Project {
        repo: false,
        folders: vec![folder("frameworks/kit/notes/", false)],
        ..project(
            "frameworks/kit/",
            ["suite", "Kit", "in-development", ""],
            "A family of repos released together.",
            "",
            "kit",
        )
    };
    // Two plans, so the row shows two milestone lines and the panel has tabs.
    let mut server = plan(
        2,
        "Server",
        "What players connect to: accounts, maps and combat.",
        &[
            "S1 Login server: Accounts and the channel list.",
            "S2 World server: Maps, movement and NPCs.",
            "S3 Combat: Skills, damage and drops.",
            "S4 Raids",
        ],
    );
    server.milestones[1].steps = steps(2, &["S2a Maps", "S2b Movement"]);
    server.milestones[2].steps = steps(1, &["S3a Skills", "S3b Damage", "S3c Drops"]);
    let rewrite = plan(
        1,
        "Rewrite",
        "The game itself, on a new engine.",
        &[
            "R1 Engine: Window, input and the game loop.",
            "R2 Rendering: Maps and characters on screen.",
            "R3 Networking",
            "R4 UI",
            "R5 Content",
            "R6 Launch",
        ],
    );
    let swamp = Project {
        repo: false,
        notes: Some("Steam via Spacewar until its own AppID.".into()),
        tracks: vec![server, rewrite],
        folders: vec![
            folder("games/godot/swamp/assets/", false),
            folder("games/godot/swamp/docs/", false),
            folder("games/godot/swamp/game/", true),
            folder("games/godot/swamp/wiki/", true),
        ],
        ..project(
            "games/godot/swamp/",
            ["game", "Swamp", "in-development", "local"],
            "Co-op swamp survival for up to 4 players.",
            "Godot 4.7, GDScript",
            "godot, co-op, survival",
        )
    };
    vec![
        workstation,
        project("archive/games/roblox/obby/", ["game", "obby", "", ""], "", "", ""),
        kit,
        project(
            "frameworks/kit/kit-core/",
            ["framework", "kit-core", "released", "local"],
            "The core library.",
            "Rust",
            "kit",
        ),
        project(
            "frameworks/kit/kit-ui/",
            ["framework", "kit-ui", "in-development", "local"],
            "Widgets on top of the core.",
            "TypeScript",
            "kit",
        ),
        swamp,
        project(
            "games/roblox/fish-dive/",
            ["game", "Fish Dive", "prototyping", "nari-games"],
            "Dive deeper, catch rarer fish, upgrade your gear.",
            "Roblox, ume",
            "roblox, ume, simulator",
        ),
        project(
            "research/2026-10-loops/",
            ["research", "Roblox Game Loops", "complete", ""],
            "Core loops of top Roblox games.",
            "Markdown",
            "roblox, game-design",
        ),
        project("tools/rename/", ["tool", "rename", "", ""], "", "", ""),
    ]
}

/// What Cleanup finds in the made-up workstation.
pub fn leftovers() -> Vec<Item> {
    let item = |rule: &str, path: &str, megabytes: u64, warning: Option<Warning>| Item {
        path: path.into(),
        rule: rule.into(),
        bytes: megabytes * 1_000_000,
        worktree: rule == "worktrees",
        warning,
    };
    let mut items = vec![
        item("rust", "tools/rename/target/", 16_400, None),
        item("dump", "frameworks/kit/_dump/", 11_200, Some(Warning::Repo)),
        item("rust", "apps/desktop/workstation/target/", 2_900, None),
        item("caches", "_cache/cargo-build/", 4_800, None),
        item("worktrees", "frameworks/kit/kit-ui/.claude/worktrees/agent-5c14/", 1_050, None),
        item("worktrees", "frameworks/kit/kit-ui/.claude/worktrees/agent-9b64/", 830, Some(Warning::Uncommitted(3))),
        item("worktrees", "frameworks/kit/kit-core/.claude/worktrees/agent-a330/", 830, Some(Warning::Locked)),
        item("node", "apps/desktop/workstation/node_modules/", 310, None),
        item("dump", "games/godot/swamp/_dump/", 86, None),
        item("godot", "games/godot/swamp/game/.godot/", 48, None),
    ];
    items.extend((0..12).map(|i| item("python", &format!("tools/rename/part-{i}/__pycache__/"), 1, None)));
    items.sort_by_key(|item| std::cmp::Reverse(item.bytes));
    items
}

/// What git says about the made-up repos.
pub fn statuses() -> Statuses {
    let status = |uncommitted, unpushed, behind, remote: Option<(&str, &str)>| Status {
        branch: "main".into(),
        uncommitted,
        unpushed: Some(unpushed),
        behind: Some(behind),
        owner: remote.map(|(owner, _)| owner.into()),
        repo: remote.map(|(_, repo)| repo.into()),
    };
    let rename = Status {
        branch: "feature/batch".into(),
        unpushed: None,
        behind: None,
        ..status(1, 0, 0, Some(("nyaridev", "rename")))
    };
    [
        ("apps/desktop/workstation/", status(4, 2, 0, Some(("nyaridev", "workstation")))),
        ("games/roblox/fish-dive/", status(0, 0, 0, Some(("nari-games", "fish-dive")))),
        ("tools/rename/", rename),
        ("frameworks/kit/kit-core/", status(0, 0, 0, Some(("nyaridev", "kit-core")))),
        ("frameworks/kit/kit-ui/", status(3, 1, 4, Some(("nyaridev", "kit-ui")))),
        ("games/godot/swamp/game/", status(0, 2, 0, None)),
        ("games/godot/swamp/wiki/", status(5, 0, 2, Some(("nari-games", "swamp-wiki")))),
    ]
    .map(|(path, status)| (path.to_string(), status))
    .into()
}

/// A git overview with enough files and commits that both lists page.
pub fn overview() -> (Option<Overview>, HashMap<String, FileDiff>, Option<Vec<Commit>>) {
    let change = |code: &str, path: String| Change { code: code.into(), path };
    let mut changes = vec![change(" M", "src/app/App.tsx".into()), change("??", "docs/notes.md".into())];
    changes.extend((1..=22).map(|i| change("??", format!("assets/tiles/tile-{i}.png"))));
    let diff = "@@ -12,4 +12,5 @@ export function App() {\n   const [view, setView] = useState(\"home\");\n-  const \
                drag = frame === \"custom\";\n+  const drag = frame !== \"native\";\n+  const mac = frame === \
                \"overlay\";\n   return (";
    let diff = FileDiff { path: changes[0].path.clone(), added: Some(2), removed: Some(1), diff: Some(diff.into()) };
    let overview = Overview {
        branch: "main".into(),
        upstream: Some("origin/main".into()),
        behind: Some(1),
        unpushed: 2,
        changes,
        commits: 45,
    };
    (Some(overview), HashMap::from([(diff.path.clone(), diff)]), Some(commits(0..20)))
}

/// Commits of that repo, newest first.
pub fn commits(which: std::ops::Range<usize>) -> Vec<Commit> {
    let subjects =
        ["Open a git overview from a repo's row", "Totals for homes and suites", "Suites open to their repos"];
    let commit = |i: usize| Commit {
        hash: format!("{i:040}"),
        short: format!("aaaaaa{}", i % 10),
        subject: subjects[i % 3].into(),
        author: "Nari".into(),
        date: format!("2026-11-{:02}T12:00:00+01:00", 28 - i % 28),
        unpushed: i < 2,
    };
    which.map(commit).collect()
}
