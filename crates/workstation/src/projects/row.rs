//! Row: one project on one line: the name (its description and path as a tooltip, its flags and what's inside), the
//! status, the git badges and the remote; then its actions as icon buttons. A line per plan in progress goes under it. A
//! suite or home opens to show the projects and important folders inside it; a repo opens its git overview. A right click
//! offers the same actions.

// ── Imports ───────────────────────────────
use std::rc::Rc;

use iro_ui::paint::{Looks, decorate, font};
use iro_ui::rune::{Cx, El, Icon, IntoPressHandler, Tx, col, row, text};
use iro_ui::style::Look;
use iro_ui::{
    Badge, BadgeTone, ContextMenu, Glyph, IconButton, IconSize, MenuAction, MenuEntry, Node, ProgressBar, headless,
    icons,
};
use workstation_core::git::Status;
use workstation_core::scan::{Folder, Project};

use super::filter::{git_of, is_flagged};
use super::line::{Columns, Lead, Line, set_menu};
use super::{badges, fold, pan, register, tag_dialog};
use crate::app::App;
use crate::milestones::{self, plan};
use crate::theme::{color, face, px, styled, words};
use crate::{history, projects};

// ── Types ─────────────────────────────────
/// What every row is drawn with.
pub struct Rows<'a> {
    pub s: &'a App,
    pub cx: &'a Cx<App>,
    pub look: &'a Rc<Look>,
    pub columns: Columns,
    /// A card's, inside its edge.
    pub width: f32,
}

/// What a right-click menu offers: its words, and what each does.
type Actions = Vec<(&'static str, Box<dyn Fn(&mut App)>)>;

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
        let entries: Vec<_> = actions.iter().map(|(label, _)| MenuEntry::Action(MenuAction::new(*label))).collect();
        let at = self.list().menu.as_ref().filter(|(of, _)| of == key).map(|(_, at)| *at);
        let choose = move |s: &mut App, picked: &str| {
            if let Some((_, act)) = actions.iter().find(|(label, _)| *label == picked) {
                act(s);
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

    /// The menu's entries every repo and folder share, in its order.
    fn repo_actions(&self, git: Option<&Status>, path: &str, name: &str, overview: bool, middle: Actions) -> Actions {
        let mut actions: Actions = Vec::new();
        let own = || (path.to_string(), name.to_string());
        if overview {
            let (path, name) = own();
            actions.push(("Git overview", Box::new(move |s| history::open(s, path.clone(), name.clone()))));
        }
        actions.extend(middle);
        if git.is_some_and(|git| git.behind.unwrap_or(0) > 0) && !self.list().pulling.contains(path) {
            let (path, name) = own();
            actions.push(("Pull from the remote", Box::new(move |s| projects::pull(s, path.clone(), name.clone()))));
        }
        let (folder, page) = (path.to_string(), path.to_string());
        actions.push(("Open folder", Box::new(move |s| projects::open_folder(s, folder.clone()))));
        if git.is_some_and(|git| git.owner.is_some()) {
            actions.push(("Open in browser", Box::new(move |s| projects::open_page(s, page.clone()))));
        }
        actions
    }

    /// One quiet button per plan still in progress: the milestone or step being worked on, a bar and "N of M done", on
    /// the row's own columns. Each opens that plan's milestones.
    fn milestone_lines(&self, p: &Project, level: usize) -> Vec<El> {
        let look = &**self.look;
        let tracks = plan::tracks_of(&p.milestones);
        let working = tracks.iter().filter_map(|track| Some((track.name, track.progress.as_ref()?)));
        let lines = working.map(|(track, progress)| {
            let quiet = [("color", "var(--iro-fg-2)"), ("font-weight", "400"), ("transform", "none")];
            let node = Node::new(&["button", "iro-button"]).attr("data-variant", Some("ghost"));
            let l = Looks::of(look.root(), styled(node.attr("data-size", Some("sm")), &quiet));
            let pad = px(look, "--iro-space-3");
            let mut name = row().gap(px(look, "--iro-space-2")).items_center().min_w(0.0);
            name = name.child(Glyph::new(&icons::FLAG).size(15.0).build(&l.rest));
            let small = font(&l.rest);
            let track_name = track.map(|track| text(format!("{track} ·")).font(small).color(color(look, "--iro-fg-3")));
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
            let what = format!(
                "{}: {}, {} of {} done",
                track.unwrap_or("Milestones"),
                progress.name(),
                progress.done,
                progress.total
            );
            let (path, track) = (p.path.clone(), track.map(String::from));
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

        let path_tip = [p.description.as_str(), p.path.as_str()];
        let tip = if p.description.is_empty() { &path_tip[1..] } else { &path_tip[..] };
        let mut first = vec![name(list, look, &p.path, &p.name, tip)];
        if is_flagged(p) {
            first.push(Badge::new("no .workstation").tone(BadgeTone::Warning).build(look));
        }
        if openable {
            first.push(muted(look, summary.join(" · ")));
        }
        let status = (!p.status.is_empty()).then(|| badges::status(look, &p.status));
        let git = git_of(p, &list.git, &list.inside).map_or(Vec::new(), |git| badges::git(look, &git));
        let remote = own.map(|git| match &git.owner {
            Some(owner) => format!("{owner}/{}", git.repo.as_deref().unwrap_or("?")),
            None => "no remote".into(),
        });
        let remote = remote.map(|remote| words(look, remote, "--iro-text-xs", "--iro-fg-4"));
        let cells = [
            badges::cell(look, first),
            badges::cell(look, status),
            badges::cell(look, git),
            badges::cell(look, remote),
        ];

        let path = || p.path.clone();
        let mut buttons = Vec::new();
        // Every milestone done: the milestone lines are gone, so a gem opens the finished plan instead.
        if !p.milestones.is_empty() && p.milestones.iter().all(|m| m.done) {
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
        if p.registered {
            let path = path();
            buttons.push(button(look, &icons::TAG, "Edit tags", move |s: &mut App| tag_dialog::open(s, &path)));
        }
        buttons.extend(self.pull_button(own, &p.path, &p.name));
        let folder = path();
        let open_folder = move |s: &mut App| projects::open_folder(s, folder.clone());
        buttons.push(button(look, &icons::FOLDER_OPEN, "Open folder", open_folder));

        let mut line = Line::new(look, self.columns, p.path.clone(), cells)
            .level(level)
            .below(self.milestone_lines(p, level))
            .actions(buttons);
        let times = fold::Times::of(look);
        if openable {
            let path = path();
            let toggle = move |s: &mut App, tx: &mut Tx| fold::toggle(&mut s.projects, &path, times, tx);
            line = line.lead(Lead::Chevron(open)).on_press(p.name.clone(), toggle);
        } else if overview {
            let (path, name) = (path(), p.name.clone());
            let show = move |s: &mut App| history::open(s, path.clone(), name.clone());
            line = line.on_press(p.name.clone(), show);
        }

        let mut middle: Actions = Vec::new();
        if !p.milestones.is_empty() {
            let path = path();
            middle.push(("Milestones", Box::new(move |s| milestones::open(s, path.clone(), None))));
        }
        let mut actions = self.repo_actions(own, &p.path, &p.name, overview, middle);
        if openable {
            let path = path();
            let words = if open { "Hide what's inside" } else { "Show what's inside" };
            actions.insert(0, (words, Box::new(move |s| s.projects.toggle = Some((path.clone(), times)))));
        }
        if is_flagged(p) {
            let path = path();
            actions.push(("Add .workstation…", Box::new(move |s| register::open(s, &path))));
        }
        if p.registered {
            let path = path();
            actions.push(("Edit tags", Box::new(move |s| tag_dialog::open(s, &path))));
        }

        let mut block = col().w_full().key(format!("{}-block", p.path));
        block = block.child(self.with_menu(&p.path, line.build(), actions, layer));
        if let Some(form) = list.register.as_ref().filter(|form| form.is_for(&p.path)) {
            block = block.child(register::view(form, &list.tags, look, layer));
        }
        let size = self.cx.layout_size(&fold::inside_key(&p.path));
        let inside = fold::build(list, look, &p.path, self.width, size, || {
            let children = inner.iter().map(|child| self.project(child, level + 1, layer)).collect::<Vec<_>>();
            let folders = p.folders.iter().map(|folder| self.folder(p, folder, level + 1, layer)).collect::<Vec<_>>();
            col().w_full().pb(px(look, "--iro-space-2")).children(children).children(folders)
        });
        // An open one and all that's inside it share a soft fill, so they read as one block.
        let mut soft = color(look, "--iro-fg");
        soft.a *= if open { 0.03 } else { 0.0 };
        block.fill(soft).children(inside)
    }

    /// An important folder inside an open project (a game home's `game/` or `docs/`), lighter than a project.
    fn folder(&self, home: &Project, folder: &Folder, level: usize, layer: &mut Vec<El>) -> El {
        let look = &**self.look;
        let git = self.list().git.get(&folder.path).filter(|_| folder.repo);
        let full = format!("{} / {}", home.name, folder.name);
        let mono = face(look, &[("font-family", "var(--iro-font-mono)"), ("font-size", "var(--iro-text-xs)")]);
        let path = text(folder.path.clone()).font(mono).color(color(look, "--iro-fg-4"));
        let cells = [
            badges::cell(
                look,
                [
                    name(self.list(), look, &folder.path, &folder.name, &[&folder.path]),
                    muted(look, if folder.repo { "repo" } else { "folder" }),
                ],
            ),
            badges::cell(look, None),
            badges::cell(look, git.map_or(Vec::new(), |git| badges::git(look, git))),
            badges::cell(look, [path]),
        ];
        let mut buttons: Vec<El> = self.pull_button(git, &folder.path, &full).into_iter().collect();
        let opened = folder.path.clone();
        let open_folder = move |s: &mut App| projects::open_folder(s, opened.clone());
        buttons.push(button(look, &icons::FOLDER_OPEN, "Open folder", open_folder));
        let mut line = Line::new(look, self.columns, folder.path.clone(), cells)
            .level(level)
            .folder()
            .lead(Lead::Icon(&icons::FOLDER))
            .actions(buttons);
        if git.is_some() {
            let (path, name) = (folder.path.clone(), full.clone());
            line = line.on_press(folder.name.clone(), move |s: &mut App| history::open(s, path.clone(), name.clone()));
        }
        let actions = self.repo_actions(git, &folder.path, &full, git.is_some(), Vec::new());
        self.with_menu(&folder.path, line.build(), actions, layer)
    }
}
