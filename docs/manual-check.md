# Manual check

What `scripts/check.py` and `scripts/smoke.py` can't cover: how the window looks and feels, the system's folder dialog,
Explorer, and the installer. Run it before a release, and after a change to the part it covers. Use the real app
(`cargo run --release`, or the installer `build.bat` puts in `release\`).

Use a **throwaway workstation** for everything that writes (an empty folder like `C:/Temp/ws-test`), and your real one
only for the read-only parts. The app's own list lives in `%APPDATA%\com.nyaridev.workstation\workstations.json`;
move that file away to see the first run again.

## 1. First run and workstations

- [ ] With no `workstations.json`, the app opens on "Add a workstation" / "Set up a new one".
- [ ] **Add** a folder without a `.workstation`: an error, with "Set it up as a new workstation".
- [ ] **Set up a new one** in the empty test folder: it asks first, then says how many files it wrote, and opens the
      new workstation. The folder now has `.workstation`, `AGENTS.md`, `.agents/`, `.configs/`, `_meta/` and the
      category folders.
- [ ] Set up the same folder again: it writes nothing ("… already there and kept").
- [ ] Settings → Workstations → **Add…** your real workstation: it opens and lists your projects.
- [ ] Switch between the two with Open in Settings → Workstations; the list follows.
- [ ] Rename the test folder in Explorer: it shows "(not found)" and the "wasn't found" message. Rename it back.
- [ ] Settings → **Remove from list** asks first, removes it from the list, and leaves the folder untouched.
- [ ] Close and reopen the app: the list and the open workstation are remembered.

## 2. The header and Settings

- [ ] No Windows frame: the header is the title bar, with the mark and the name at the left, the tabs for
      Projects and Cleanup in the window's middle, and the Disk space and Settings buttons and window buttons at the
      right. On Windows the corners are as round as the cards', with a hairline along them and no shadow; maximized
      or snapped to a side they're square, with nothing showing through.
- [ ] No other line around the window or past its round corners, in light or dark, focused or not.
- [ ] The window opens by spreading out from its middle and closes by drawing back into it, from the X, Alt+F4, the
      taskbar and the tray, with no frame, shadow or flash left standing around it. Opened again from the tray while
      it's closing, it stays. The header's Minimize plays it too, and so does coming back from there.
- [ ] A project and both side panels open and close smoothly, also when clicked again halfway.
- [ ] Dragging each edge of the window resizes it smoothly: what's inside keeps to the edge, with no shaking, no stale
      strip and no lag, on the list, in Settings and with a side panel open. Where the window gets too small for the
      remotes, they fade out and the columns glide over; wider again, they come back the same way.
- [ ] Dragging the empty part of the header moves the window; dragging to the top edge
      maximizes, to a side snaps it, with no gap at the screen's edges. Double-clicking the empty part maximizes and
      restores.
- [ ] Minimize, Maximize (its icon turns into Restore) and Close work.
- [ ] Right-clicking the empty part of the header opens the app's own menu, not Windows': Maximize or Restore down,
      Minimize, Settings (Projects from there), Close, and Quit Workstation while "Close to tray" is on. Each one works.
- [ ] The tabs and the Settings button work inside the header, and clicking or dragging them doesn't move the window.
      The gray mark glides to the tab you pick, and Settings has none. The name does nothing but move the window.
- [ ] The first-run screen has the header too.
- [ ] Settings → Theme: Light and Dark switch the whole window at once, dialogs and panels too, and are remembered
      after a restart, without a flash of the other one. System follows Windows when you change its color mode.
- [ ] Settings → "Use the system title bar", then restart: the Windows frame is back, the header has no window
      buttons and doesn't drag. Turn it off and restart: the custom header returns.
- [ ] Settings is one page, each section a card. Settings and back: the project list keeps
      its filters and scroll. Clicking the mark or the name from Settings
      goes back to the projects.
- [ ] Right-clicking the search field offers Cut, Copy, Paste and Select all; an error's text offers Copy. An empty part
      of the window offers nothing, and text in the list can't be selected.
- [ ] With a panel or dialog open, its buttons work even where they lie over the header.

## 3. The project list (real workstation, read-only)

- [ ] Groups appear in order (Games, Apps, Tools, Frameworks, Research, Ideas, Archive…) with counts.
- [ ] Every project with a `.workstation` is there, one line each: name, status, git numbers (a pencil
      for uncommitted changes, an arrow for unpushed commits, each with a tooltip), the remote's `owner/name`, the branch
      and the size line up under their headings in every row. Hovering the name shows the description, the path and
      what's inside. The sizes come in some seconds after the start.
- [ ] Pointing at a row, or reaching it with Tab, shows its buttons before the size, and nothing else on it moves.
- [ ] Scrolling with the wheel is smooth over a long list, with the pointer over the rows.
- [ ] Right-clicking the search field, or text selected anywhere, opens a menu in the app's own look (on macOS the
      system's); Cut, Copy, Paste and Select all work, and typing goes on in the field afterwards.
- [ ] **Pin to the top** (the pin that shows on a hovered row, or the right-click menu) moves a project to the Pinned card
      at the top; Unpin puts it back in its kind. Pins are still there after a restart, and each workstation has its own.
      Scrolled down, what's above the project stays where it is and only what's below moves up.
- [ ] Search finds by name, description, path, stack and notes; several words must all match. Rows fold away and back
      as you type, also when typing fast.
- [ ] A suite (ume) is one row; clicking anywhere on it (not its buttons) opens its repos, each with its own
      row, git numbers and Edit tags. A game home opens to `game/`, `wiki/`, `docs/`, `assets/`, `saves/` (repos with git
      numbers), not `.agents/` or `builds/`.
- [ ] A suite or game home shows no branch: its git numbers add up the repos inside it.
- [ ] The kind tabs (All, Games, Apps…) show one kind at a time; their counts follow the other filters.
- [ ] **Tags** in the Filters menu lists every tag with its count; picking two shows only projects with both. Picked tags
      show as chips (× removes one). Escape or a click outside closes the list.
- [ ] The Filters menu: Status, Owner and Stack each filter; "Needs attention" keeps only flagged projects, as does the
      banner's **Show them** (which turns into **Show all**). Each one in use shows as a chip; "Clear filters" resets
      everything but the order.
- [ ] The eye right of the search is open at first. A click closes it: released, complete and archived projects fold away,
      and the kind counts follow. Picking one of those statuses in Filters still shows them, "Clear filters" leaves the
      eye as it is, and it's the same after a restart. When a search finds only hidden ones, a button shows them.
- [ ] **Sort by** in the Filters menu: Name (the default) orders each group by name; Last edited puts the project you
      last changed a file in first (edit one in another app, switch back: it moves up). Projects whose folder is
      missing go last.
- [ ] Set a kind, a tag, a filter and Last edited, quit from the tray and start again: they're all back (the search
      starts empty). Another workstation keeps its own.
- [ ] Rest the pointer on a project whose name ends in "…": the name rolls smoothly to its end, waits, rolls back and starts over;
      moving away rolls it back. Short names stay still, and nothing moves with reduced motion on.
- [ ] **Open folder** (the open-folder icon) opens the project in Explorer.
- [ ] Right-clicking a project or folder row opens a menu with the same actions as its buttons (and Expand,
      Git overview), and each one works.
- [ ] Take a comma out of a project's `.workstation`: its row says **Config incorrect** within seconds. The badge opens a
      window with what's wrong, and **Open file** opens the file. Put the comma back: the badge and the window go.
- [ ] A project with milestones left shows one line per track under its row (name, bar, "x of y done"); clicking a
      line opens the Milestones panel on that track. With every milestone done the lines go, and a gem button
      before the tag button opens the finished plan ("Every milestone is done").
- [ ] The Milestones panel and the git overview slide in and out. With the pointer on their left edge, and only there, a handle fades in and brightens while it's held;
      dragging it follows the pointer without lag, a double-click glides back to the usual width, and the width is
      kept after a restart.
- [ ] The header's Disk space button opens a panel with each workstation's size (Windows' folder properties count in 1024s: 473 GB there is 508 GB here)
      and its projects under it, the largest first. It says so while it measures, and the window stays smooth meanwhile;
      opened again it shows the same sizes at once, until Measure again.
- [ ] **Sort by** Size in the Filters menu puts the largest of each group first. **Size bars in the list**, in
      Settings and on at first, fills each row from its left, the largest project's nearly to the row's end. Both are
      remembered; until the first sizes are there, the Disk space button shows a spinner.
- [ ] **Cleanup** (the tab in the header) lists what can go within seconds, the most first, with nothing ticked. Pointing at
      a line shows a button that opens its folder. A worktree with uncommitted changes says so, and its card's tick
      leaves it out.
- [ ] A bar with a percentage shows how far the first search is; **Search again** keeps the list and shows a short one
      in the heading. The search field narrows the list by project, path or kind, and a card's tick then takes only what shows.
- [ ] Make `C:/Temp/ws-test/tools/x/_dump/a.txt`, search again, tick it and move it: a question comes first, then it's in
      the Recycle Bin and off the list. With a file in it open in a program that locks it, it stays and the app says why.
- [ ] **Edit list** turns the app's own rules on and off, adds a name (`*.bak`) and takes it off again; each change
      searches again, and it's the same after a restart. `*` alone is refused.
- [ ] While a plan has something left to do, its done milestones are one line ("4 done") that opens to them.
- [ ] In the panel every milestone has a progress bar of its own: full once it's done, as far as its steps are when it
      has some, empty otherwise.
- [ ] Each track says what it covers over its milestones. A milestone with `steps` folds out to them in the panel (the one
      being worked on starts open), the row names the step being worked on, and both count
      steps.
- [ ] Picking a filter or a kind folds rows and chips away and back, with no jump; with reduced motion on, at once.

## 4. Git

- [ ] Repos show their branch; ones with changes show "N uncommitted" and "N unpushed" (compare with `git status`).
- [ ] Plain folders (ideas, research, suites) show no git numbers.
- [ ] "Has changes" keeps only repos with uncommitted or unpushed work.
- [ ] Clicking a repo's row (an app, a suite's repo, a game home's `game/` or `wiki/`) opens its git overview: the
      branch and what it tracks, unpushed and behind counts, uncommitted files, and the latest commits with the
      unpushed ones marked. Compare with `git log --oneline` and `git status`. Refresh, Escape and a click beside the
      panel work; nothing is fetched or changed. The folder icon beside × opens the repo's folder; for a repo with a
      remote, the open-in-browser icon opens its page.
- [ ] In the overview, each changed file shows +added −removed and opens to its diff (compare with `git diff HEAD`);
      an untracked or binary file says why it has none, and a huge one is cut with "… N more lines". Line numbers
      match the file; long paths show their end. Past 20 files, "Load 20 more" adds the next ones, and past 20
      commits the same. A repo with hundreds of changed files and thousands of commits still opens quickly: the
      branch and file list first, then the first diffs and commits.
- [ ] Commit something in a terminal, switch back to the app: the row's git numbers update.
- [ ] Right-click a repo with a remote (or a repo folder inside a home): **Open in browser** opens its page (GitHub or
      another host, from `origin`, ssh or https). Repos without a remote don't offer it.
- [ ] Pull (the down-arrow icon) shows only on repos, and repo folders inside a home, that are behind their
      upstream as of the last fetch (the app never fetches). Push a commit from another clone, `git fetch` in this
      one, switch back: Pull shows. Pull: "Pulled 1 commit into …", the files are there, and the button goes away.
      With a local commit the remote doesn't have and a new remote commit, Pull refuses with
      git's reason and changes nothing. A private repo without saved credentials fails with git's reason, never a
      hang. Offline (unplug or turn off Wi-Fi), Pull says it couldn't reach the remote within about 8 seconds.

## 5. Live updates (test workstation)

- [ ] Create `tools/hello/` in Explorer: within a second it appears, flagged "no .workstation".
- [ ] Rename it: the old row goes, the new one appears. Delete it: it goes.
- [ ] Edit a description in a project's `.workstation` by hand and save: the list shows it.
- [ ] Break that `.workstation` (delete a comma): a red banner names the file and line; the project is still listed and
      not flagged. Fix it: the banner goes.
- [ ] Save files inside a project, or run `pnpm install` in one: the list doesn't flicker or rescan.
- [ ] Create `archive/tools/old/`: it shows in the Archive group with no flag and no Add .workstation button. Move a
      project with a `.workstation` into `archive/`: it shows there with its name and tags, unflagged.

## 6. Registering and tags (test workstation)

- [ ] On `tools/hello/` (create it again), **Add .workstation…** (the file-plus icon) opens a prefilled
      form: name, kind `tool`, status, owner, and a stack guessed from its files (add a `Cargo.toml` or `package.json`
      to see the guess).
- [ ] Empty description: the form refuses.
- [ ] Type "CLI Tool" in tags and press Enter: it becomes `cli-tool`. Suggestions come from tags in use.
- [ ] **Create .workstation**: the flag goes, the row shows the description and tags. `tools/hello/.workstation` has
      the documented keys in order and no `path`.
- [ ] **Edit tags** (the tag icon, or the right-click menu) on a registered project opens a dialog: its own
      tags as chips on top, then every tag in use to tick, with how many projects have it. Ticking one never moves the
      list. Typing narrows it, and Enter adds what's typed, new or not. Remove one, add one, Save tags: only that file's `tags` changed. Cancel or Escape changes
      nothing.
- [ ] A repo with a GitHub remote prefills Owner with the remote's owner; a repo without one says `local`.

## 7. Installers

- [ ] `build.bat` puts `Workstation-<version>-setup.exe` in `release\`. It installs without asking for admin, and
      Workstation shows its icon in the taskbar and Start menu.
- [ ] Over an installed 1.0.1: the old version closes and goes (one Workstation in Settings → Apps and in the Start
      menu), and the workstations, filters and settings are still there.
- [ ] "Set up a new one" works in the installed app (the kit is inside it).
- [ ] Uninstall from Settings → Apps: the app goes; `%APPDATA%\com.nyaridev.workstation` (the workstation list and
      settings) stays.
- [ ] macOS (the release's `.dmg`): the window buttons sit over the header's left end, the header drags the window,
      and the menu-bar icon works. Linux (the `.AppImage`): the header draws its own buttons and the tray icon shows.
      On Linux, "Open at login" starts the app hidden after signing in again; on macOS its window opens.

## 8. Updates

Needs a published release newer than the installed one: install the older version's installer, then publish the newer
release. A development run (`cargo run`) never checks.

- [ ] About 10 seconds after start, a banner under the header says `Workstation <newer> is out. You have <older>.`
      Without a network connection there's no banner; Settings → App → About shows the error in one line.
- [ ] Later hides the banner until the next start.
- [ ] Update and restart: the banner shows the download's progress, the installer runs on its own, and the new
      version opens with the same workstations and settings. On macOS the button says Download and opens the release's
      page.
- [ ] Settings → App → About: Check now finds it too; "Check for updates" off means no banner at the next start.

## 9. Tray and starting with the system

The tray and closing work in `cargo run`; the start entry and the installer's box need an installed build.

- [ ] The tray shows Workstation's icon with the tooltip "Workstation". A left click shows the window; a right click
      opens the menu at the pointer: Open Workstation, Settings and Quit Workstation, each of which works. On Windows
      it's in the app's own look, light or dark, whole above the taskbar, and Esc or a click anywhere else closes it.
- [ ] Switching Windows mode between light and dark (Settings → Personalization → Colors) turns the tray icon and the open
      window's taskbar button black or white, without a restart.
- [ ] Installed, on Windows: right-clicking the taskbar button offers the pinned projects, Settings and Quit Workstation.
      A project opens as a click on its row does, whether the app runs, sits in the tray or is closed.
- [ ] With "Close to tray" on (the default), closing the window hides it and the app keeps running; turned off,
      closing quits.
- [ ] Starting Workstation again while it runs brings the open window forward instead of a second copy.
- [ ] Installer: the first page has "Start Workstation with Windows", checked on a new PC, and as it's set now over an
      older version. Install with it checked: Settings → App → About shows "Start with Windows" on, and Task Manager →
      Startup apps lists Workstation.
- [ ] Sign out and in: Workstation starts hidden in the tray (minimized when "Close to tray" is off), and Task
      Manager shows it at 0% CPU and GPU, before and after opening it and closing it to the tray again.
- [ ] Turn "Start with Windows" off: the Startup apps entry goes. Uninstalling removes it too.

## Kit upgrades

- [ ] Stage the release separately and preview a workstation with edited rules and local knowledge.
- [ ] Confirm collisions show both paths and existing notes remain unchanged after applying additions.
- [ ] Verify previously unchanged files update only with a trusted previous manifest. Inspect a retained original.
