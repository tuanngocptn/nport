//! Whole-app tests: the real `App` on the [`Fake`] backend, driven through the AccessKit tree the
//! way a screen reader sees it (spec §6.2). One binary, one module per area — photocraft's layout.

mod backend;
mod demo;
mod history;
mod inspector;
mod new_tunnel;
mod nodes;
mod settings;
mod shell;
mod shots;
mod tunnels;
mod update;

use egui_kittest::kittest::{By, NodeT, Queryable, by};
use egui_kittest::{Harness, Node};
use nport_ui::App;
use nport_ui::backend::Fake;
use nport_ui::theme::{self, fonts::FontSource};

/// The app on `fake` in a 1200×756 window, with bundled fonts and no motion (so frames settle).
pub fn harness(fake: &Fake) -> Harness<'static, App> {
    let mut h = Harness::builder()
        .with_size([1200.0, 756.0])
        .with_context_setup(|ctx| {
            theme::install(ctx, &FontSource::bundled());
            theme::set_reduced_motion(ctx, true);
        })
        .build_ui_state(
            |ui, app: &mut App| app.ui(ui),
            App::new(Box::new(fake.clone())),
        );
    settle(&mut h);
    h
}

/// A few frames: one to send, one to receive, one to draw what arrived.
pub fn settle(h: &mut Harness<'_, App>) {
    h.run_steps(4);
}

/// The old app's `data-*` hooks are AccessKit author ids here.
pub fn id(id: &str) -> By<'_> {
    by().predicate(move |node| node.author_id() == Some(id))
}

pub fn click(h: &mut Harness<'_, App>, id_: &str) {
    h.get(id(id_)).click();
    settle(h);
}

/// Every label in the window, whitespace-collapsed — the old smoke test's "text length" probe.
pub fn window_text(h: &Harness<'_, App>) -> String {
    fn walk(node: Node<'_>, out: &mut String) {
        if let Some(label) = node.accesskit_node().label() {
            out.push_str(&label);
            out.push(' ');
        }
        if let Some(value) = node.accesskit_node().value() {
            out.push_str(&value);
            out.push(' ');
        }
        for child in node.children() {
            walk(child, out);
        }
    }
    let mut out = String::new();
    walk(h.root(), &mut out);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
