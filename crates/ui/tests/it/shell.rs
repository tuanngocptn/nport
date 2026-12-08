use egui_kittest::kittest::Queryable;
use nport_ui::backend::{Fake, Request};
use nport_ui::{App, Screen};

use crate::{click, harness, id, settle};

#[test]
fn startup_asks_for_settings_onboarding_tunnels_and_each_number_once() {
    let fake = Fake::new();
    let _h = harness(&fake);
    let sent = fake.state().sent.clone();
    for request in [
        Request::ReadSettings,
        Request::NeedsOnboarding,
        Request::ListTunnels,
        Request::ServerLimits,
        Request::NetworkCapacity,
        Request::Stars,
    ] {
        assert_eq!(
            sent.iter().filter(|r| **r == request).count(),
            1,
            "{request:?} in {sent:?}"
        );
    }
}

#[test]
fn every_nav_row_opens_its_screen() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    for screen in Screen::NAV {
        click(&mut h, &format!("screen:{}", screen.id()));
        assert_eq!(h.state().screen, screen);
    }
}

#[test]
fn the_new_tunnel_button_opens_new_tunnel() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    h.get_by_label("New tunnel").click();
    settle(&mut h);
    assert_eq!(h.state().screen, Screen::NewTunnel);
}

#[test]
fn exactly_tunnels_inspector_and_nodes_carry_a_count() {
    let fake = Fake::new();
    let h = harness(&fake);
    for screen in [Screen::Tunnels, Screen::Inspector, Screen::Nodes] {
        let hook = format!("nav-count:{}", screen.id());
        let count = h.get(id(&hook));
        assert!(!count.value().unwrap_or_default().is_empty(), "{screen:?}");
    }
    for screen in [Screen::History, Screen::Settings] {
        let hook = format!("nav-count:{}", screen.id());
        assert!(h.query(id(&hook)).is_none(), "{screen:?}");
    }
    assert_eq!(h.get(id("nav-count:nodes")).value().as_deref(), Some("2"));
}

#[test]
fn unknown_network_capacity_is_a_dash_never_zero() {
    let fake = Fake::new();
    fake.state().capacity = None;
    let h = harness(&fake);
    assert_eq!(h.get(id("nav-count:nodes")).value().as_deref(), Some("—"));
    // Nodes online, the meter's value and the update status: three dashes, no zeros.
    assert!(h.get_all_by_label("—").count() >= 3);
    assert!(h.query_by_label("0 of 0").is_none());
}

#[test]
fn the_sidebar_meter_shows_the_networks_headroom() {
    let fake = Fake::new();
    let h = harness(&fake);
    // The heading, and the meter it labels.
    assert_eq!(h.get_all_by_label("Network capacity").count(), 2);
    h.get_by_label("47 of 380");
}

#[test]
fn onboarding_shows_when_needed_and_skip_dismisses_it_for_good() {
    let fake = Fake::new();
    fake.state().onboarding = true;
    let mut h = harness(&fake);
    h.get(id("onboarding:overlay"));
    click(&mut h, "onboarding:skip");
    assert!(h.query(id("onboarding:overlay")).is_none());
    assert!(fake.state().sent.contains(&Request::FinishOnboarding));
    assert!(!fake.state().onboarding);
}

#[test]
fn onboarding_start_button_dismisses_it_for_good() {
    let fake = Fake::new();
    fake.state().onboarding = true;
    let mut h = harness(&fake);
    h.get(id("onboarding:overlay"));
    click(&mut h, "onboarding:start");
    assert!(h.query(id("onboarding:overlay")).is_none());
    assert!(fake.state().sent.contains(&Request::FinishOnboarding));
    assert!(!fake.state().onboarding);
}

#[test]
fn onboarding_is_absent_when_not_needed() {
    let fake = Fake::new();
    let h = harness(&fake);
    assert!(h.query(id("onboarding:overlay")).is_none());
    assert!(h.query(id("move:overlay")).is_none());
}

#[test]
fn moving_to_applications_is_offered_before_onboarding_and_closes_the_window() {
    let fake = Fake::new();
    fake.state().offer_move = true;
    fake.state().onboarding = true;
    let mut h = harness(&fake);
    h.get(id("move:overlay"));
    assert!(h.query(id("onboarding:overlay")).is_none());
    // A kept menu bar icon would otherwise turn the close into a hide.
    h.state_mut().shell.menu_bar = true;
    assert!(h.state().closes_to_menu_bar());
    click(&mut h, "move:go");
    assert!(fake.state().sent.contains(&Request::MoveToApplications));
    assert!(
        !h.state().closes_to_menu_bar(),
        "the moved copy runs; this one quits"
    );
}

#[test]
fn not_now_hides_the_move_offer_and_shows_onboarding() {
    let fake = Fake::new();
    fake.state().offer_move = true;
    fake.state().onboarding = true;
    let mut h = harness(&fake);
    click(&mut h, "move:later");
    assert!(h.query(id("move:overlay")).is_none());
    h.get(id("onboarding:overlay"));
    assert!(!fake.state().sent.contains(&Request::MoveToApplications));
}

#[test]
fn a_failed_move_says_so_and_keeps_this_copy_running() {
    let fake = Fake::new();
    fake.state().offer_move = true;
    fake.state().moves = false;
    let mut h = harness(&fake);
    click(&mut h, "move:go");
    h.get(id("move:overlay"));
    assert!(
        crate::window_text(&h).contains("Couldn't move it"),
        "{}",
        crate::window_text(&h)
    );
    h.state_mut().shell.menu_bar = true;
    assert!(h.state().closes_to_menu_bar());
}

#[test]
fn a_tunnel_reaching_four_connections_is_counted_live() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    h.get_by_label("0 live");
    h.state_mut().shell.reopening = None;
    fake.push(nport_ui::backend::Msg::Started(Ok(
        nport_ui::backend::TunnelSummary {
            url: "https://myapp.nport.link".into(),
            subdomain: "myapp".into(),
            expires_at: 0,
            local_port: 3000,
            local_host: None,
        },
    )));
    fake.connect_all("myapp", "fra05");
    settle(&mut h);
    h.get_by_label("1 live");
    assert_eq!(h.get(id("nav-count:tunnels")).value().as_deref(), Some("1"));
}

#[test]
fn quitting_drains_the_backend() {
    let fake = Fake::new();
    let h = harness(&fake);
    let mut app: App = h.into_state();
    eframe::App::on_exit(&mut app);
    assert!(fake.state().shut_down);
}

#[test]
fn the_window_is_opaque_and_starts_at_the_old_size() {
    let viewport = nport_ui::viewport(None);
    assert_eq!(viewport.transparent, Some(false));
    assert_eq!(viewport.inner_size, Some(egui::vec2(1200.0, 756.0)));
    assert_eq!(viewport.min_inner_size, Some(egui::vec2(720.0, 480.0)));
}

#[test]
fn the_star_count_shows_once_known_and_is_a_dash_until_then() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    assert!(h.query_by_label("Star NPort on GitHub —").is_some());
    fake.push(nport_ui::backend::Msg::Stars(1204));
    settle(&mut h);
    assert!(h.query_by_label("Star NPort on GitHub 1,204").is_some());
    click(&mut h, "screen:settings");
    let text = crate::window_text(&h);
    assert!(
        text.contains("Star on GitHub 1,204"),
        "the Settings pill too: {text}"
    );
}

#[test]
fn the_sites_embed_hides_the_coffee_card_star_pill_and_support_section() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    let before = crate::window_text(&h);
    assert!(before.contains("Support the project"), "{before}");
    h.state_mut().shell.embed = true;
    settle(&mut h);
    let text = crate::window_text(&h);
    // The sidebar is still there, so the absences below mean something.
    h.get(id("screen:tunnels"));
    assert!(!text.contains("Support the project"), "{text}");
    assert!(h.query_by_label("Star NPort on GitHub —").is_none());
    click(&mut h, "screen:settings");
    let text = crate::window_text(&h);
    assert!(!text.contains("Star on GitHub"), "{text}");
}
