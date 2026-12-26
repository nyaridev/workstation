//! Line: the list's rows, all on the same columns: a chevron or icon, the name, the status, the git badges, the remote,
//! then the actions. A project, a folder inside one and a milestone each are a line; what's inside a project starts under
//! its name.

// ── Imports ───────────────────────────────
use iro_ui::paint::{Looks, anim, decorate, transition};
use iro_ui::rune::{El, Icon, IntoPressHandler, col, el, icon, row};
use iro_ui::style::Look;
use iro_ui::{Node, headless, icons};

use super::pan;
use crate::app::App;
use crate::theme::{color, px};

// ── Types ─────────────────────────────────
/// The columns' sizes in points, the same for every line.
#[derive(Clone, Copy)]
pub struct Columns {
    /// From the card's edge to the chevron, and after the actions.
    pub inset: f32,
    pub chevron: f32,
    pub gap: f32,
    /// A line's height: what a one-line row holds.
    pub line: f32,
    name: f32,
    status: f32,
    /// The remote's column; none in a small window, which keeps the git badges whole.
    remote: Option<f32>,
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
    lead: Lead,
    /// Above and below the line.
    pad: f32,
    cells: [El; 4],
    /// The last cell takes the room its text needs, not the remote's column.
    fit: bool,
    below: Vec<El>,
    actions: Vec<El>,
    press: Option<Press>,
}

// ── Public API ────────────────────────────
impl Columns {
    /// The columns in a window `width` wide.
    pub fn new(look: &Look, width: f32) -> Columns {
        // shortcut: fixed column widths; they don't follow the text size. Measure them if that starts to matter.
        let narrow = width < 960.0;
        let space = |token| px(look, token);
        Columns {
            inset: space("--iro-space-3") + space("--iro-space-2"),
            chevron: 14.0,
            gap: space("--iro-space-2") + 2.0,
            line: space("--iro-control-lg") - space("--iro-space-2") * 2.0,
            name: if narrow { 160.0 } else { 192.0 },
            status: 120.0,
            remote: (!narrow).then_some(192.0),
            between: space("--iro-space-3"),
        }
    }

    /// How far in a line at `level` starts.
    fn nest(&self, level: usize) -> f32 {
        (self.chevron + self.gap) * level as f32
    }

    /// Three cells on the first columns, for a line under a project's: its name, a bar and a count.
    pub fn under(&self, level: usize, [name, bar, count]: [El; 3]) -> El {
        row()
            .gap(self.between)
            .items_center()
            .child(name.w(self.name - self.nest(level)))
            .child(row().w(self.status).items_center().child(bar.w_full()))
            .child(count)
    }
}

impl<'a> Line<'a> {
    /// A line with its name, status, git and remote cells.
    pub fn new(look: &'a Look, columns: Columns, key: impl Into<String>, cells: [El; 4]) -> Line<'a> {
        Line {
            look,
            columns,
            key: key.into(),
            label: String::new(),
            level: 0,
            lead: Lead::Nothing,
            pad: px(look, "--iro-space-3"),
            cells,
            fit: false,
            below: Vec::new(),
            actions: Vec::new(),
            press: None,
        }
    }

    pub fn level(mut self, level: usize) -> Line<'a> {
        self.level = level;
        self
    }

    pub fn lead(mut self, lead: Lead) -> Line<'a> {
        self.lead = lead;
        self
    }

    /// A lower line, for a folder, whose path takes the room it needs.
    pub fn folder(mut self) -> Line<'a> {
        self.pad = px(self.look, "--iro-space-2");
        self.fit = true;
        self
    }

    /// More lines under the first, from the name's column on.
    pub fn below(mut self, lines: Vec<El>) -> Line<'a> {
        self.below = lines;
        self
    }

    /// Icon buttons at the end.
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
        let Columns { inset, chevron, gap, line, name, status, remote, between } = self.columns;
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
        let mut cells = row()
            .h(line)
            .gap(between)
            .items_center()
            .child(first.w(name - self.columns.nest(self.level)))
            .child(second.w(status))
            .child(third.flex_basis(0.0).grow(1.0));
        if self.fit {
            cells = cells.child(last);
        } else if let Some(width) = remote {
            cells = cells.child(last.w(width).justify_end());
        }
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

        // Room for three buttons in every line, so the columns before them end in the same place.
        let small = px(self.look, "--iro-control-sm");
        let between = px(self.look, "--iro-space-1");
        let actions = row()
            .min_w(small * 3.0 + between * 2.0 + px(self.look, "--iro-space-2") + inset)
            .justify_end()
            .gap(between)
            .pr(inset)
            .mt(self.pad + (line - small) / 2.0)
            .children(self.actions);

        let mut item = decorate(row(), &l).radius(0.0).items_start().w_full();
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
        item = item.child(content).child(actions);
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
