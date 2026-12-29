<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/banner-dark.png" />
    <img src="assets/brand/banner-light.png" width="100%" alt="Workstation: every project in one folder, at a glance" />
  </picture>
</p>

<p align="center">
  <a href="https://github.com/nyaridev/workstation/releases/latest"><b>Download</b></a> ·
  <a href="#install">Install</a> ·
  <a href="#use">Use</a> ·
  <a href="#the-folder-layout-or-the-app">Folder layout</a> ·
  <a href="#develop">Develop</a>
</p>

- Workstation is a desktop app for Windows, macOS and Linux that lists every project in one folder.
- Each row shows the project's status, tags, plan and size, and what Git hasn't committed or pushed yet.
- Cleanup finds builds, caches and other files you can make again, and moves what you tick to the Recycle Bin or Trash.
- It changes nothing in your projects until you save, pull or clean up.

For example, your folder holds two games and an app. The row for the game Swamp says 5 files changed and 2 commits not
pushed. Open it to see that the changes are in its `wiki` repo and the commits in its `game` repo.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/app-dark.png" />
    <img src="docs/assets/app-light.png" width="100%" alt="The project list: games and apps with their status, Git changes and milestones" />
  </picture>
</p>

## Install

1. Download the file for your system from the [latest release](https://github.com/nyaridev/workstation/releases/latest):

   | System | File |
   | --- | --- |
   | Windows 10 or 11 | `-setup.exe` |
   | macOS 13 or newer | `.dmg` |
   | Linux, with a Vulkan or OpenGL driver | `.AppImage` or `.deb` |

2. Open it. The app isn't signed by Microsoft or Apple, so the first time your system asks:
   - **Windows:** choose **More info**, then **Run anyway**.
   - **macOS:** allow it in **System Settings → Privacy & Security**.
3. Add a workstation, which is a folder with a `.workstation` file at its top. For a new one, choose **Set up a new one**
   and pick an empty folder.

Workstation looks for updates at start and every six hours, unless you turn that off, and installs one only when you click.
On macOS it opens the download page instead.

**Coming from 1.0.1 or older:** those versions can't update to 1.1.0, so download it once from the release page. On Windows
it takes the old version's place. Your workstations and settings stay.

## Use

| To… | Do this |
| --- | --- |
| Find a project | Search, pick a kind such as **Games**, or filter by status, tag or uncommitted changes |
| See what's inside one | Open its row for its repos, folders and milestones |
| Get the newest commits | Click the down arrow on a repo that's behind |
| Describe a project | Add its `.workstation` file from the list. It keeps the name, status, tags and plan, and moves with the folder |
| See what takes space | Open **Disk space** for each workstation and project, the largest first |
| Free some of it | Open **Cleanup**, tick what can go, and change what it looks for if you like |

The list follows your folder: add, move or remove a project and it shows up at once. You can have several workstations, such
as one for work and one at home.

## The folder layout, or the app?

This repo holds two things:

- **The kit** (`kit/`) is a folder layout for all your projects, with rules, skills and templates for AI agents. Most
  people want this. It installs nothing.
- **The app** shows the projects in such a folder. You can use it without the kit, and the kit without it.

**To set up the kit,** you need PowerShell 7 and a clone or download of this repo:

```powershell
pwsh -NoProfile -File setup-kit.ps1 -Destination "D:/WORKSTATION"
```

It never overwrites a file that's already there. Then follow "First steps" in the new folder's `README.md`. The app's **Set
up a new one** does the same.

**To upgrade a workstation you already have,** put the newer kit in a fresh folder and follow the
[synchronization guide](kit/_meta/docs/sync.md). It keeps your own changes.

**For AI agents:**

- When the user asks vaguely ("set up this workstation for me", "install this"), ask which of the two they mean before
  installing anything, and recommend the kit.
- Never copy `kit/` by hand. It stores `.agents/` as `dot-agents/` and `AGENTS.md` as `AGENTS.kit.md`, and the script gives
  them their real names.
- After the setup, walk the user through "First steps".
- For the GitHub owners table, ask the user for their own account and orgs, or read `gh api user --jq .login` and confirm
  it. Never use `nyaridev`: that's the kit's author, not the user.

## Develop

1. Install [Rust](https://rustup.rs). `cargo` gets the right version of it, and everything else, at the first build.
2. Quit an installed Workstation: only one runs at a time.
3. Run `cargo run`.

| Command | What |
| --- | --- |
| `cargo run -- --data-dir <folder>` | The app on settings of its own, beside an installed one |
| `python -B scripts/check.py` | Lint and every test. Also needs Python, Node and PowerShell 7 |
| `cargo build`, then `python -B scripts/smoke.py` | Checks the real app out of sight, on Windows |
| `build.bat` | The Windows installer, in `release/`. Needs Python and [NSIS](https://nsis.sourceforge.io) |

More is in [AGENTS.md](AGENTS.md), the [folder layout](docs/layout.md), the [.workstation format](docs/workstation-file.md)
and the [decisions](docs/adr).

## License

[MIT](LICENSE)
