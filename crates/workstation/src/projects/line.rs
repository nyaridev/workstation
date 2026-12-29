//! Line: the list's rows, all on the same columns: a chevron or icon, the name, the status, what git says, the repo, the
//! size at the end. The actions show before the size, where the repo leaves room. A project, a folder inside one and a
//! milestone each are a line; what's inside a project starts under its name.

// ── Imports ───────────────────────────────
use std::cell::Cell;

use iro_ui::paint::{Looks, anim, decorate, transition};
use iro_ui::rune::{Anim, El, Icon, IntoPressHandler, Live, col, el, icon, row};
use iro_ui::style::Look;
use iro_ui::{Node, headless, icons};

use super::pan;
use crate::app::App;
use crate::motion::{curve, spring};
use crate::theme::{color, px, words};

// ── Constants ─────────────────────────────
/// Under this width the window is small.
const NARROW: f32 = 1120.0;
/// The remote's part of the repo's column, without the room after it.
const REMOTE: f32 = 192.0;
/// How much of the text color is in a size bar: enough to see its end, too little to get in the way of what's on it.
const BAR: f32 = 0.07;

// ── Types ─────────────────────────────────
/// The sizes of the columns that change with the window's: the remote goes in a small window, which keeps the branch.
/// They glide there without the window being drawn again.
pub struct Spread {
    /// The window is small; `None` before it has a size.
    narrow: Cell<Option<bool>>,
    name: Live<f32>,
    /// With the room after it.
    remote: Live<f32>,
    /// How much of the remote shows, from 0 to 1.
    shown: Live<f32>,
}

/// The columns' sizes in points, the same for every line.
#[derive(Clone)]
pub struct Columns {
    /// From the card's edge to the chevron, and after the actions.
    pub inset: f32,
    pub chevron: f32,
    pub gap: f32,
    /// A line's height: what a one-line row holds.
    pub line: f32,
    name: Live<f32>,
    status: f32,
    git: f32,
    size: f32,
    remote: Live<f32>,
    shown: Live<f32>,
    /// How they change.
    glide: Anim,
    /// Between two columns.
    between: f32,
}

/// What's in front of a line's name.
pub enum Lead {
    Nothing,
    /// It opens to show more, and does or doesn't now.
    Chevron(bool),
    Icon(&'static Icon),
}

type Press = Box<dyn FnOnce(headless::Button) -> headless::Button>;

/// One line, built up and then drawn with [`Line::build`].
pub struct Line<'a> {
    look: &'a Look,
    columns: Columns,
    key: String,
    /// How a screen reader names the line's button.
    label: String,
    /// How deep inside other projects it is.
    level: usize,
    /// How far across the line the bar behind it goes, from 0 to 1.
    bar: f32,
    lead: Lead,
    /// Above and below the line.
    pad: f32,
    cells: [El; 4],
    /// How much room it takes on the disk, in words.
    size: Option<El>,
    below: Vec<El>,
    actions: Vec<El>,
    press: Option<Press>,
}

// ── Public API ────────────────────────────
/// The room between two columns.
pub fn between(look: &Look) -> f32 {
    px(look, "--iro-space-3")
}

impl Spread {
    pub fn new() -> Spread {
        Spread { narrow: Cell::new(None), name: Live::new(0.0), remote: Live::new(0.0), shown: Live::new(0.0) }
    }

    /// Follows the window's `width`, `None` until it's been laid out; `between` is the room between two columns.
    pub fn fit(&self, width: Option<f32>, between: f32) {
        let narrow = width.map(|width| width < NARROW);
        let before = self.narrow.get();
        if before.is_some() && (narrow.is_none() || before == narrow) {
            return;
        }
        self.narrow.set(narrow);
        let narrow = narrow == Some(true);
        // shortcut: fixed column widths; they don't follow the text size. Measure them if that starts to matter.
        let sizes = if narrow { [208.0, 0.0, 0.0] } else { [264.0, between + REMOTE, 1.0] };
        for (live, size) in [&self.name, &self.remote, &self.shown].into_iter().zip(sizes) {
            _ = if before.is_none() { live.snap(size) } else { live.set(size) };
        }
    }
}

impl Columns {
    pub fn new(look: &Look, spread: &Spread) -> Columns {
        let space = |token| px(look, token);
        Columns {
            inset: space("--iro-space-3") + space("--iro-space-2"),
            chevron: 14.0,
            gap: space("--iro-space-2") + 2.0,
            line: space("--iro-control-lg") - space("--iro-space-2") * 2.0,
            name: spread.name.clone(),
            status: 120.0,
            git: 104.0,
            size: 64.0,
            remote: spread.remote.clone(),
            shown: spread.shown.clone(),
            glide: curve(look, "--iro-dur-slow"),
            between: between(look),
        }
    }

    /// How far in a line at `level` starts.
    fn nest(&self, level: usize) -> f32 {
        (self.chevron + self.gap) * level as f32
    }

    /// `cell` as wide as the name's column, which ends in the same place at every level.
    fn named(&self, level: usize, cell: El) -> El {
        let nest = self.nest(level);
        row().live_width(self.name.smooth_with(self.glide)).mr(-nest).pr(nest).items_center().child(cell.w_full())
    }

    /// What each column holds, in words over a list of lines inside cards.
    pub fn headings(&self, look: &Look) -> El {
        let word = |s: &str| words(look, s, "--iro-text-xs", "--iro-fg-4");
        // The card's own edge comes before a line's start.
        let edge = self.inset + 1.0;
        row()
            .w_full()
            .h(px(look, "--iro-control-sm"))
            .gap(self.between)
            .items_center()
            .pl(edge + self.nest(1))
            .pr(edge)
            .child(self.named(0, word("Name")))
            .child(word("Status").w(self.status))
            .child(word("Git").w(self.git))
            .child(row().flex_basis(0.0).grow(1.0).min_w(0.0).child(word("Repo")))
            .child(row().w(self.size).justify_end().child(word("Size")))
    }

    /// The repo's cell: `remote`, which goes in a small window, and what stays, such as the branch.
    pub fn repo(&self, remote: El, rest: Option<El>) -> El {
        let remote = row()
            .live_width(self.remote.smooth_with(self.glide))
            .live_opacity(self.shown.smooth_with(self.glide))
            .clip_x()
            .child(row().w(REMOTE).items_center().child(remote));
        row().items_center().min_w(0.0).shrink().child(remote).children(rest)
    }

    /// Three cells on the first columns, for a line under a project's: its name, a bar and a count.
    pub fn under(&self, level: usize, [name, bar, count]: [El; 3]) -> El {
        row()
            .gap(self.between)
            .items_center()
            .child(self.named(level, name))
            .child(row().w(self.status).items_center().child(bar.w_full()))
            .child(count)
    }
}

impl<'a> Line<'a> {
    /// A line with its name, status, git and repo cells.
    pub fn new(look: &'a Look, columns: Columns, key: impl Into<String>, cells: [El; 4]) -> Line<'a> {
        Line {
            look,
            columns,
            key: key.into(),
            label: String::new(),
            level: 0,
            bar: 0.0,
            lead: Lead::Nothing,
            pad: px(look, "--iro-space-2"),
            cells,
            size: None,
            below: Vec::new(),
            actions: Vec::new(),
            press: None,
        }
    }

    pub fn level(mut self, level: usize) -> Line<'a> {
        self.level = level;
        self
    }

    /// Fills this much of the line, from its left, behind all that's on it.
    pub fn bar(mut self, length: f32) -> Line<'a> {
        self.bar = length;
        self
    }

    pub fn lead(mut self, lead: Lead) -> Line<'a> {
        self.lead = lead;
        self
    }

    /// A lower line, for a folder.
    pub fn folder(mut self) -> Line<'a> {
        self.pad = px(self.look, "--iro-space-1");
        self
    }

    /// What's in the last column.
    pub fn size(mut self, size: Option<El>) -> Line<'a> {
        self.size = size;
        self
    }

    /// More lines under the first, from the name's column on.
    pub fn below(mut self, lines: Vec<El>) -> Line<'a> {
        self.below = lines;
        self
    }

    /// Icon buttons before the size.
    pub fn actions(mut self, actions: Vec<El>) -> Line<'a> {
        self.actions = actions;
        self
    }

    /// Makes the whole line a button, named `label`; the buttons and tooltips on it keep working.
    pub fn on_press<M: 'static>(
        mut self,
        label: impl Into<String>,
        press: impl IntoPressHandler<M> + 'static,
    ) -> Line<'a> {
        self.label = label.into();
        self.press = Some(Box::new(move |b| b.on_press(press)));
        self
    }

    // shortcut: iro-ui's ListItem built again on the app's columns; its title takes a text, not cells.
    pub fn build(self) -> El {
        let Columns { inset, chevron, gap, line, status, git, size, between, .. } = self.columns;
        let pressable = self.press.is_some();
        let node = Node::new(&["div", "iro-list-item"]).flag("data-stretched", pressable);
        let hit = Node::new(&["button", "iro-list-item-hit"]);
        let lit = node.clone().has(hit.clone().state(iro_ui::Ps::Hover, true));
        let root = self.look.root();
        let l = Looks {
            rest: root.child(node.clone()),
            hover: root.child(if pressable { lit.clone() } else { node.clone() }),
            active: root.child(if pressable { lit } else { node.clone() }),
            focus: root.child(node),
            group: false,
        };

        let lead = match self.lead {
            Lead::Nothing => el(),
            Lead::Icon(i) => icon(i, chevron).color(color(self.look, "--iro-fg-3")),
            Lead::Chevron(open) => {
                let part = l.part(Node::new(&["span", "iro-list-item-chevron"]).flag("data-open", open));
                icon(&icons::CHEVRON_RIGHT, chevron)
                    .color(color(self.look, "--iro-fg-3"))
                    .rotate(if open { std::f32::consts::FRAC_PI_2 } else { 0.0 })
                    .rotate_motion(anim(transition(&part.rest, "rotate")))
                    .a11y_hidden()
            }
        };
        let [first, second, third, last] = self.cells;
        let cells = row()
            .h(line)
            .gap(between)
            .items_center()
            .child(self.columns.named(self.level, first))
            .child(second.w(status))
            .child(third.w(git))
            .child(last.flex_basis(0.0).grow(1.0));
        let below = (!self.below.is_empty()).then(|| col().items_start().children(self.below));
        let text = col().grow(1.0).flex_basis(0.0).min_w(0.0).gap(2.0).child(cells).children(below);
        let content = row()
            .grow(1.0)
            .flex_basis(0.0)
            .min_w(0.0)
            .gap(gap)
            .items_start()
            .pl(inset + self.columns.nest(self.level))
            .pr(px(self.look, "--iro-space-3"))
            .py(self.pad)
            .child(row().w(chevron).h(line).center().child(lead))
            .child(text);

        // Room for four buttons in every line, so the column before them ends in the same place.
        let small = px(self.look, "--iro-control-sm");
        let between = px(self.look, "--iro-space-1");
        let actions = row()
            .min_w(small * 4.0 + between * 3.0)
            .justify_end()
            .gap(between)
            .mt(self.pad + (line - small) / 2.0)
            .children(self.actions);
        let size =
            row().w(size + inset).h(line).mt(self.pad).pr(inset).items_center().justify_end().children(self.size);
        let size = size.key(format!("{}-size", self.key));

        // There without a length too, so it grows out of the left edge and goes back into it.
        let mut fill = color(self.look, "--iro-fg");
        fill.a *= BAR;
        let bar = el().w_frac(self.bar).h_full().fill(fill).motion(spring(self.look, "--iro-dur-slow"));
        let bar = row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert().a11y_hidden().child(bar);
        let bar = bar.key(format!("{}-bar", self.key));
        let mut item = decorate(row(), &l).radius(0.0).items_start().w_full().hover_group().child(bar);
        if let Some(press) = self.press {
            let part = Looks::of(&l.rest, hit);
            let button = decorate(el(), &part)
                .radius(0.0)
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .focus_ring(2.0, -2.0, color(self.look, "--iro-focus"))
                .label(self.label)
                .key(format!("{}-line", self.key));
            let mut button = headless::Button::new(button);
            if let Lead::Chevron(open) = self.lead {
                button = button.expanded(open);
            }
            item = item.child(press(button).build());
        }
        item = item.child(content).child(actions).child(size);
        if root.number("--iro-move").unwrap_or(1.0) > 0.0 {
            item = item.on_hover_change(pan::hover(self.key.clone()));
        }
        item.key(self.key)
    }
}

/// Opens a line's right-click menu, or closes it.
pub fn set_menu(key: String) -> impl Fn(&mut App, Option<(f32, f32)>) + Clone {
    move |s, at| s.projects.menu = at.map(|at| (key.clone(), at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_remotes_column_closes_in_a_small_window_and_opens_again() {
        let spread = Spread::new();
        let sizes = |spread: &Spread| (spread.name.get(), spread.remote.get(), spread.shown.get());
        spread.fit(None, 12.0);
        assert_eq!(sizes(&spread), (264.0, 204.0, 1.0));
        spread.fit(Some(900.0), 12.0);
        assert_eq!(sizes(&spread), (208.0, 0.0, 0.0));
        // A view that runs again doesn't know the width.
        spread.fit(None, 12.0);
        assert_eq!(sizes(&spread), (208.0, 0.0, 0.0));
        spread.fit(Some(1200.0), 12.0);
        assert_eq!(sizes(&spread), (264.0, 204.0, 1.0));
    }
}
