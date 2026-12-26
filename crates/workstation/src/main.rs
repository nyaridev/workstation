//! Workstation: lists every project of a WORKSTATION folder and watches for changes.

use iro_ui::rune::{self, AppSpec, Cx, El, col};
use iro_ui::{Settings, Style};

struct App;

fn view(_: &App, _: &mut Cx<App>) -> El {
    let look = iro_ui::look(Style::Clean, &Settings::default());
    iro_ui::root(&look, col(), Vec::new())
}

fn main() {
    rune::run(AppSpec::<App> {
        fonts: iro_ui::fonts::FILES,
        families: iro_ui::fonts::FAMILIES,
        ..AppSpec::new("Workstation", (1200.0, 780.0), || App, view)
    });
}
