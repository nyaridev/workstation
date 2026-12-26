//! The made-up projects and their git statuses, covering every flag and a few kinds.

use std::collections::HashMap;

use workstation_core::git::{Change, Commit, FileDiff, Overview, Status};
use workstation_core::scan::{Folder, Milestone, Project, Step};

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
        milestones: Vec::new(),
    }
}

// Each milestone as "name: what it covers", the first `done` of them done.
fn plan(done: usize, track: Option<&str>, milestones: &[&str]) -> Vec<Milestone> {
    let one = |(i, line): (usize, &&str)| {
        let (name, description) = line.split_once(": ").map_or((*line, None), |(name, d)| (name, Some(d.into())));
        Milestone { name: name.into(), done: i < done, description, track: track.map(String::from), steps: Vec::new() }
    };
    milestones.iter().enumerate().map(one).collect()
}

fn steps(done: usize, names: &[&str]) -> Vec<Step> {
    names.iter().enumerate().map(|(i, n)| Step { name: n.to_string(), done: i < done, description: None }).collect()
}

fn folder(path: &str, repo: bool) -> Folder {
    let name = path.trim_end_matches('/').rsplit('/').next().unwrap_or(path);
    Folder { path: path.into(), name: name.into(), repo }
}

// ── Public API ────────────────────────────
/// A small made-up workstation, in the scan's order.
pub fn projects() -> Vec<Project> {
    let workstation = Project {
        milestones: plan(
            3,
            None,
            &[
                "M15 Settings tabs: Workstations and App, each a tab.",
                "M16 Tray and autostart: start with the system, close to the tray.",
                "M17 Installers: Windows, macOS and Linux from GitHub Actions.",
                "M18 Release v1.0.0: check everything by hand, then ship.",
            ],
        ),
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
        Some("Server"),
        &[
            "S1 Login server: Accounts and the channel list.",
            "S2 World server: Maps, movement and NPCs.",
            "S3 Combat: Skills, damage and drops.",
            "S4 Raids",
        ],
    );
    server[1].steps = steps(2, &["S2a Maps", "S2b Movement"]);
    server[2].steps = steps(1, &["S3a Skills", "S3b Damage", "S3c Drops"]);
    let rewrite = plan(
        1,
        Some("Rewrite"),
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
        milestones: server.into_iter().chain(rewrite).collect(),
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
    let commit = |i: usize| Commit {
        hash: format!("{i:040}"),
        short: format!("aaaaaa{}", i % 10),
        subject: ["Open a git overview from a repo's row", "Totals for homes and suites", "Suites open to their repos"]
            [i % 3]
            .into(),
        author: "Nari".into(),
        date: format!("2026-11-{:02}T12:00:00+01:00", 28 - i),
        unpushed: i < 2,
    };
    let overview = Overview {
        branch: "main".into(),
        upstream: Some("origin/main".into()),
        behind: Some(1),
        unpushed: 2,
        changes,
        commits: 45,
    };
    (Some(overview), HashMap::from([(diff.path.clone(), diff)]), Some((0..20).map(commit).collect()))
}
