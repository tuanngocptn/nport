//! The site's live demo (ADR-0084): the real `App` on the seeded [`Demo`] backend.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use nport_ui::App;
use nport_ui::backend::Demo;
use nport_ui::theme::{self, fonts::FontSource};

use crate::{click, settle};

fn demo() -> Harness<'static, App> {
    let mut h = Harness::builder()
        .with_size([1200.0, 756.0])
        .with_context_setup(|ctx| {
            theme::install(ctx, &FontSource::bundled());
            theme::set_reduced_motion(ctx, true);
        })
        .build_ui_state(
            |ui, app: &mut App| app.ui(ui),
            App::new(Box::new(Demo::new())),
        );
    settle(&mut h);
    h
}

#[test]
fn the_demo_opens_with_two_live_tunnels_their_traffic_and_a_history() {
    let mut h = demo();
    let shell = &h.state().shell;
    assert_eq!(shell.rows.len(), 2);
    assert!(
        shell.rows.iter().all(|r| r.connections_up == 4),
        "{:?}",
        shell.rows
    );
    assert!(shell.exchanges.len() >= 30, "{}", shell.exchanges.len());
    h.get_by_label("https://myapp.nport.link");
    h.get_by_label("https://stripe-hooks.nport.link");

    click(&mut h, "screen:history");
    h.get_by_label("demo-for-lan.nport.link");
}
