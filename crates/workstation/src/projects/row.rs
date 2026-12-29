//! Row: one project on one line: the name (its description, its path and what's inside as a tooltip, its flags), the
//! status, the git numbers, the repo and the size; under the pointer its actions as icon buttons too. A line per plan in
//! progress goes under it. A suite or home opens to show the projects and important folders inside it; a repo opens its
//! git overview. A right click offers the same actions.

// ── Imports ───────────────────────────────
use std::rc::Rc;

use iro_ui::paint::{Looks, decorate, font};
use iro_ui::rune::{El, Icon, IntoPressHandler, col, row, text};
use iro_ui::style::Look;
use iro_ui::{
    Badge, BadgeTone, ContextMenu, Glyph, IconButton, IconSize, MenuAction, MenuEntry, Node, ProgressBar, format_bytes,
    headless, icons,
};
use workstation_core::git::Status;
use workstation_core::scan::{Folder, Project};

use super::filter::{git_of, is_flagged};
use super::line::{Columns, Lead, Line, set_menu};
use super::{badges, pan, pins, problems, register, tag_dialog, toggle};
use crate::app::App;
use crate::milestones::{self, plan};
use crate::theme::{color, face, px, styled, words};
use crate::{history, motion, projects, sizes};

// ── Types ─────────────────────────────────
/// What every row is drawn with.
pub struct Rows<'a> {
    pub s: &'a App,
    pub look: &'a Rc<Look>,
    pub columns: Columns,
}

/// An entry of a right-click menu: its icon, its words and what it does.
struct Action {
    icon: &'static Icon,
    words: &'static str,
    act: Box<dyn Fn(&mut App)>,
}

/// What a right-click menu offers, in its sections.
type Actions = [Vec<Action>; 3];

// ── Constants ─────────────────────────────
/// A menu with this many entries or more has a line between its sections.
const SECTIONS_FROM: usize = 4;

// ── Private helpers ───────────────────────
fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

fn button<M: 'static>(look: &Look, icon: &'static Icon, label: &str, press: impl IntoPressHandler<M> + 'static) -> El {
    IconButton::new(icon, label).size(IconSize::Sm).on_press(press).build(look)
}

fn muted(look: &Look, s: impl Into<String>) -> El {
    words(look, s, "--iro-text-xs", "--iro-fg-3")
}

fn action(icon: &'static Icon, words: &'static str, act: impl Fn(&mut App) + 'static) -> Action {
    Action { icon, words, act: Box::new(act) }
}

/// The menu's rows.
fn entries(actions: &Actions) -> Vec<MenuEntry> {
    let lines = actions.iter().map(Vec::len).sum::<usize>() >= SECTIONS_FROM;
    let mut entries = Vec::new();
    for section in actions.iter().filter(|section| !section.is_empty()) {
        if lines && !entries.is_empty() {
            entries.push(MenuEntry::Separator);
        }
        entries.extend(section.iter().map(|a| MenuEntry::Action(MenuAction::new(a.words).icon(a.icon))));
    }
    entries
}

fn pin_words(pinned: bool) -> &'static str {
    if pinned { "Unpin" } else { "Pin to the top" }
}

/// A project's or folder's name, with a tooltip.
fn name(list: &projects::State, look: &Look, key: &str, name: &str, tip: &[&str]) -> El {
    let font = face(look, &[("font-weight", "500")]);
    let name = pan::name(list, key, name, font, color(look, "--iro-fg"));
    match tip {
        [] => name,
        [first, rest @ ..] => rest.iter().fold(name.help(*first), |name, line| name.help_row(*line)),
    }
}

impl Rows<'_> {
    fn list(&self) -> &projects::State {
        &self.s.projects
    }

    /// `line` with a right-click menu of `actions`.
    fn with_menu(&self, key: &str, line: El, actions: Actions, layer: &mut Vec<El>) -> El {
        let entries = entries(&actions);
        let at = self.list().menu.as_ref().filter(|(of, _)| of == key).map(|(_, at)| *at);
        let choose = move |s: &mut App, picked: &str| {
            if let Some(action) = actions.iter().flatten().find(|action| action.words == picked) {
                (action.act)(s);
            }
        };
        ContextMenu::new(format!("{key}-row"), &entries, at, line)
            .on_choose(set_menu(key.to_string()), choose)
            .build(&**self.look, layer)
            // Its own button takes the focus, and the menu's items are its buttons too.
            .focusable(false)
    }

    /// The button that pulls a repo, when the remote has commits this copy lacks (as of the last fetch).
    fn pull_button(&self, git: Option<&Status>, path: &str, name: &str) -> Option<El> {
        if git?.behind.unwrap_or(0) == 0 {
            return None;
        }
        let (repo, name) = (path.to_string(), name.to_string());
        let pull = IconButton::new(&icons::ARROW_DOWN, "Pull from the remote")
            .size(IconSize::Sm)
            .loading(self.list().pulling.contains(path))
            .on_press(move |s: &mut App| projects::pull(s, repo.clone(), name.clone()));
        Some(pull.build(&**self.look))
    }

    /// The menu's entries every repo and folder share: what it shows, then where else it is.
    fn repo_actions(&self, git: Option<&Status>, path: &str, name: &str, overview: bool) -> Actions {
        let own = || (path.to_string(), name.to_string());
        let (mut shows, mut places) = (Vec::new(), Vec::new());
        if overview {
            let (path, name) = own();
            let open = move |s: &mut App| history::open(s, path.clone(), name.clone());
            shows.push(action(&icons::GIT_COMMIT, "Git overview", open));
        }
        if git.is_some_and(|git| git.behind.unwrap_or(0) > 0) && !self.list().pulling.contains(path) {
            let (path, name) = own();
            let pull = move |s: &mut App| projects::pull(s, path.clone(), name.clone());
            places.push(action(&icons::ARROW_DOWN, "Pull from the remote", pull));
        }
        let (folder, page) = (path.to_string(), path.to_string());
        let open = move |s: &mut App| projects::open_folder(s, folder.clone());
        places.push(action(&icons::FOLDER_OPEN, "Open folder", open));
        if git.is_some_and(|git| git.owner.is_some()) {
            let open = move |s: &mut App| projects::open_page(s, page.clone());
            places.push(action(&icons::EXTERNAL_LINK, "Open in browser", open));
        }
        [shows, places, Vec::new()]
    }

    /// One quiet button per plan still in progress: the milestone or step being worked on, a bar and "N of M done", on
    /// the row's own columns. Each opens that plan's milestones.
    fn milestone_lines(&self, p: &Project, level: usize) -> Vec<El> {
        let look = &**self.look;
        let several = p.tracks.len() > 1;
        let working = p.tracks.iter().filter_map(|track| Some((track.name.as_str(), plan::progress_of(track)?)));
        let lines = working.map(|(track, progress)| {
            let quiet = [("color", "var(--iro-fg-2)"), ("font-weight", "400"), ("transform", "none")];
            let node = Node::new(&["button", "iro-button"]).attr("data-variant", Some("ghost"));
            let l = Looks::of(look.root(), styled(node.attr("data-size", Some("sm")), &quiet));
            let pad = px(look, "--iro-space-3");
            let mut name = row().gap(px(look, "--iro-space-2")).items_center().min_w(0.0);
            name = name.child(Glyph::new(&icons::FLAG).size(15.0).build(&l.rest));
            let small = font(&l.rest);
            // The only track needs no name here.
            let track_name = several.then(|| text(format!("{track} ·")).font(small).color(color(look, "--iro-fg-3")));
            let now =
                text(progress.name().to_string()).font(small).color(color(look, "--iro-fg-2")).truncate().shrink();
            name = name.child(row().gap(px(look, "--iro-space-1")).min_w(0.0).shrink().children(track_name).child(now));
            let bar = ProgressBar::new(Some(progress.done as f32 / progress.total as f32)).small(true).build(look);
            let count = muted(look, format!("{} of {} done", progress.done, progress.total));
            // Pulled back by its padding, so its columns start where the row's do; its fill reaches out past them.
            let line = decorate(row(), &l)
                .ml(-pad)
                .pl(pad)
                .pr(pad)
                .w_fit()
                .justify_start()
                .child(self.columns.under(level, [name, bar, count]));
            let what = format!("{}: {}, {} of {} done", track, progress.name(), progress.done, progress.total);
            let (path, track) = (p.path.clone(), Some(track.to_string()));
            headless::Button::new(line)
                .label(what)
                .on_press(move |s: &mut App| milestones::open(s, path.clone(), track.clone()))
                .build()
        });
        lines.collect()
    }

    /// A project's row, and under it its form or what's inside while they're open.
    pub fn project(&self, p: &Project, level: usize, layer: &mut Vec<El>) -> El {
        let look = &**self.look;
        let list = self.list();
        let inner = list.inside.get(&p.path).map_or(&[][..], Vec::as_slice);
        let mut summary = Vec::new();
        if !inner.is_empty() {
            summary.push(plural(inner.len(), "project"));
        }
        if !p.folders.is_empty() {
            summary.push(plural(p.folders.len(), "folder"));
        }
        let openable = !summary.is_empty();
        let open = list.expanded.contains(&p.path);
        // Its own repo (a game home's `game/`), not the totals of the repos inside a suite.
        let own = list.git.get(&p.path).filter(|_| p.repo);
        // A repo of its own opens its git overview; a home or suite that holds one opens itself.
        let overview = !openable && own.is_some();

        let summary = summary.join(" · ");
        let tip = [p.description.as_str(), p.path.as_str(), summary.as_str()];
        let tip: Vec<&str> = tip.into_iter().filter(|line| !line.is_empty()).collect();
        let mut first = vec![name(list, look, &p.path, &p.name, &tip)];
        if is_flagged(p) {
            first.push(Badge::new("no .workstation").tone(BadgeTone::Warning).build(look));
        }
        first.extend(problems::badge(look, p));
        let status = (!p.status.is_empty()).then(|| badges::status(look, &p.status));
        let git = git_of(p, &list.git, &list.inside).map(|git| badges::git(look, &git));
        let remote = own.map(|git| match &git.owner {
            Some(owner) => format!("{owner}/{}", git.repo.as_deref().unwrap_or("?")),
            None => "no remote".into(),
        });
        let repo = own.zip(remote).map(|(git, remote)| {
            let remote = words(look, remote, "--iro-text-xs", "--iro-fg-3").truncate().shrink();
            let branch = (!git.branch.is_empty()).then(|| badges::quiet_branch(look, &git.branch));
            self.columns.repo(remote, branch)
        });
        let cells = [
            badges::cell(look, first),
            badges::cell(look, status),
            row().children(git.into_iter().flatten()),
            badges::cell(look, repo),
        ];
        // A project whose folder is gone holds nothing.
        let size = sizes::by_path(self.s).get(&p.path).filter(|bytes| **bytes > 0);
        let size = size.map(|bytes| words(look, format_bytes(*bytes), "--iro-text-xs", "--iro-fg-2"));

        let path = || p.path.clone();
        let mut buttons = Vec::new();
        // Under the pointer or the focus alone.
        let mut quiet = |button: El| buttons.push(button.group_opacity(0.0, 1.0));
        // Only the list's own rows: what's inside a suite stays there.
        let pinned = (level == 0).then(|| pins::of(self.s).contains(&p.path));
        if let Some(pinned) = pinned {
            let path = path();
            let icon = if pinned { &icons::PIN_OFF } else { &icons::PIN };
            quiet(button(look, icon, pin_words(pinned), move |s: &mut App| pins::toggle(s, &path)));
        }
        // Tags can't be written to a file that isn't right.
        let tags = p.registered && p.problems.is_empty();
        if tags {
            let path = path();
            quiet(button(look, &icons::TAG, "Edit tags", move |s: &mut App| tag_dialog::open(s, &path)));
        }
        let folder = path();
        let open_folder = move |s: &mut App| projects::open_folder(s, folder.clone());
        quiet(button(look, &icons::FOLDER_OPEN, "Open folder", open_folder));
        // These say something about the project, so they always show.
        // Every milestone done: the milestone lines are gone, so a gem opens the finished plan instead.
        if !p.tracks.is_empty() && !plan::is_left(&p.tracks) {
            let path = path();
            let open = move |s: &mut App| milestones::open(s, path.clone(), None);
            buttons.push(button(look, &icons::GEM, "Milestones: all done", open));
        }
        if is_flagged(p) {
            let path = path();
            let add = IconButton::new(&icons::FILE_PLUS, "Add .workstation…")
                .size(IconSize::Sm)
                .disabled(list.register.as_ref().is_some_and(|form| form.is_for(&p.path)))
                .on_press(move |s: &mut App| register::open(s, &path));
            buttons.push(add.build(look));
        }
        buttons.extend(self.pull_button(own, &p.path, &p.name));

        let mut line = Line::new(look, self.columns.clone(), p.path.clone(), cells)
            .level(level)
            .bar(sizes::bar(self.s, &p.path))
            .size(size)
            .below(self.milestone_lines(p, level))
            .actions(buttons);
        if openable {
            let path = path();
            line = line.lead(Lead::Chevron(open)).on_press(p.name.clone(), move |s: &mut App| toggle(s, &path));
        } else if overview {
            let (path, name) = (path(), p.name.clone());
            let show = move |s: &mut App| history::open(s, path.clone(), name.clone());
            line = line.on_press(p.name.clone(), show);
        }

        let mut actions = self.repo_actions(own, &p.path, &p.name, overview);
        let [shows, _, changes] = &mut actions;
        if openable {
            let path = path();
            let (icon, words) = if open { (&icons::CHEVRON_UP, "Collapse") } else { (&icons::CHEVRON_DOWN, "Expand") };
            shows.insert(0, action(icon, words, move |s| toggle(s, &path)));
        }
        if !p.tracks.is_empty() {
            let path = path();
            shows.push(action(&icons::FLAG, "Milestones", move |s| milestones::open(s, path.clone(), None)));
        }
        if let Some(pinned) = pinned {
            let path = path();
            let icon = if pinned { &icons::PIN_OFF } else { &icons::PIN };
            changes.push(action(icon, pin_words(pinned), move |s| pins::toggle(s, &path)));
        }
        if is_flagged(p) {
            let path = path();
            changes.push(action(&icons::FILE_PLUS, "Add .workstation…", move |s| register::open(s, &path)));
        }
        if !p.problems.is_empty() {
            let path = path();
            changes.push(action(&icons::ALERT_CIRCLE, "Show what's wrong", move |s| problems::open(s, path.clone())));
        }
        if tags {
            let path = path();
            changes.push(action(&icons::TAG, "Edit tags", move |s| tag_dialog::open(s, &path)));
        }

        let mut block = col().w_full().key(format!("{}-block", p.path));
        block = block.child(self.with_menu(&p.path, line.build(), actions, layer));
        if is_flagged(p) {
            let form = list.register.as_ref().filter(|form| form.is_for(&p.path));
            let form = form.map(|form| register::view(form, &list.tags, look, layer));
            block = block.child(motion::fold(look, format!("{}-form", p.path), form));
        }
        let inside = (openable && open).then(|| {
            let children = inner.iter().map(|child| self.project(child, level + 1, layer)).collect::<Vec<_>>();
            let folders = p.folders.iter().map(|folder| self.folder(p, folder, level + 1, layer)).collect::<Vec<_>>();
            col().w_full().pb(px(look, "--iro-space-2")).children(children).children(folders)
        });
        // An open one and all that's inside it share a soft fill, so they read as one block.
        let mut soft = color(look, "--iro-fg");
        soft.a *= if open { 0.03 } else { 0.0 };
        block.fill(soft).children(openable.then(|| motion::fold(look, format!("{}-fold", p.path), inside)))
    }

    /// An important folder inside an open project (a game home's `game/` or `docs/`), lighter than a project.
    fn folder(&self, home: &Project, folder: &Folder, level: usize, layer: &mut Vec<El>) -> El {
        let look = &**self.look;
        let git = self.list().git.get(&folder.path).filter(|_| folder.repo);
        let full = format!("{} / {}", home.name, folder.name);
        let mono = face(look, &[("font-family", "var(--iro-font-mono)"), ("font-size", "var(--iro-text-xs)")]);
        let path = text(folder.path.clone()).font(mono).color(color(look, "--iro-fg-4")).truncate().shrink();
        let branch = git.filter(|git| !git.branch.is_empty()).map(|git| badges::quiet_branch(look, &git.branch));
        let cells = [
            badges::cell(
                look,
                [
                    name(self.list(), look, &folder.path, &folder.name, &[&folder.path]),
                    muted(look, if folder.repo { "repo" } else { "folder" }),
                ],
            ),
            badges::cell(look, None),
            row().children(git.map(|git| badges::git(look, git)).into_iter().flatten()),
            badges::cell(look, [path].into_iter().chain(branch)),
        ];
        let opened = folder.path.clone();
        let open_folder = move |s: &mut App| projects::open_folder(s, opened.clone());
        let mut buttons = vec![button(look, &icons::FOLDER_OPEN, "Open folder", open_folder).group_opacity(0.0, 1.0)];
        buttons.extend(self.pull_button(git, &folder.path, &full));
        let mut line = Line::new(look, self.columns.clone(), folder.path.clone(), cells)
            .level(level)
            .folder()
            .lead(Lead::Icon(&icons::FOLDER))
            .actions(buttons);
        if git.is_some() {
            let (path, name) = (folder.path.clone(), full.clone());
            line = line.on_press(folder.name.clone(), move |s: &mut App| history::open(s, path.clone(), name.clone()));
        }
        let actions = self.repo_actions(git, &folder.path, &full, git.is_some());
        self.with_menu(&folder.path, line.build(), actions, layer)
    }
}
