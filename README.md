<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/banner-dark.svg" />
    <img src="assets/brand/banner-light.svg" width="100%" alt="Workstation — every project in one folder, at a glance" />
  </picture>
</p>

<p align="center">
  <a href="#run"><b>Run</b></a> ·
  <a href="docs/layout.md">Layout</a> ·
  <a href="docs/workstation-file.md">.workstation</a> ·
  <a href="AGENTS.md">Agents</a> ·
  <a href="docs/adr">Decisions</a>
</p>

- Workstation lists every project in one folder and shows its Git status, on Windows, macOS and Linux.
- It changes nothing on its own: it writes a project's details when you save them, and pulls a repo when you click Pull.
- It looks for updates at start and every six hours, unless you turn that off, and installs one only when you click.

For example, add a folder containing two games and a desktop app. Filter by `game` to see the two games
and open either row to inspect its repository.

- **Every project at a glance.** Grouped by kind, with search, tags, status and a "has changes" filter.
- **Git in every row.** Each repo's branch, uncommitted changes and unpushed commits.
- **Projects that describe themselves.** Each one keeps its name, status, tags and milestones in a `.workstation` file
  that moves with it. Folders without one are flagged; add one or edit tags from the list.
- **Live.** Add, move or remove a project folder and the list follows.
- **Several workstations.** Work and personal, or one per person. Set up a new one in an empty folder and it gets the
  layout, agent rules and templates.

## The folder layout, or the app?

This repo holds two things:

- **The kit** (`kit/`): the WORKSTATION folder layout, with its agent rules, skills and templates. This is what most
  people want. It needs nothing installed.
- **The app**: the desktop program that shows a workstation's projects. Building it from source needs Rust.

**For AI agents:** when the user asks vaguely ("set up this workstation for me", "install this"), ask which one they
mean before installing anything, and recommend the kit.

**Setting up the kit** in a folder the user picks needs PowerShell 7, from a clone or download of this repo:

```powershell
pwsh -NoProfile -File setup-kit.ps1 -Destination "D:/WORKSTATION"
```

It copies the kit under its real file names (the kit stores `.agents/` as `dot-agents/` and `AGENTS.md` as
`AGENTS.kit.md`, so don't copy `kit/` by hand) and never overwrites a file that's already there. The app's **Set up a
new one** button does the same thing. Then walk the user through "First steps" in the new workstation's `README.md`.
For the GitHub owners table, ask the user for their own account and orgs (or read `gh api user --jq .login` and confirm
it). Never use `nyaridev`, this repo's owner: that's the kit's author, not the user.

**Upgrading** a workstation you already have: put the newer kit in a fresh folder, then follow
[the synchronization guide](kit/_meta/docs/sync.md). It keeps your own changes.

## Run

1. Download the file for your system from the
   [latest release](https://github.com/nyaridev/workstation/releases/latest) and open it:
   - **Windows 10 or 11:** the `-setup.exe`. If Windows warns about an unknown publisher, choose More info, then Run
     anyway.
   - **macOS:** the `.dmg`. The first time, allow the app in System Settings → Privacy & Security: it isn't signed by
     Apple.
   - **Linux:** the `.AppImage` or the `.deb`.
2. **Add a workstation** (a folder with a `.workstation` file at its top), or **Set up a new one** in an empty folder
   and fill in the GitHub owners table in its `AGENTS.md`.

When a new version is out, a banner under the header installs it. On macOS it opens the download page instead.

**Coming from 1.0.1 or older:** those versions can't update to 2.0.0, so install it once from the release page. On
Windows it takes the old version's place. Your workstations and settings stay.

## Develop

Needs [Rust](https://rustup.rs). `cargo` gets the right version of it, and everything else, at the first build. Quit an
installed Workstation first: only one runs at a time.

```bash
cargo run
```

| Command | What |
| --- | --- |
| `cargo run -- --data-dir <folder>` | The app on settings of its own, beside an installed one |
| `python -B scripts/check.py` | Lint and every test. Needs Python, Node and PowerShell 7 too |
| `cargo build`, then `python -B scripts/smoke.py` | Checks the real app out of sight, on Windows |
| `build.bat` | The Windows installer, in `release/`. Needs [NSIS](https://nsis.sourceforge.io) |

GitHub runs the checks on Windows, macOS and Linux. [docs/manual-check.md](docs/manual-check.md) covers what they can't.

## License

MIT. See [LICENSE](LICENSE).
