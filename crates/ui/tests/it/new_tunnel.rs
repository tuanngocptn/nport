use egui::accesskit::Role;
use egui::{Key, Modifiers, OutputCommand};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable, by};
use nport_contract::ErrorCode;
use nport_ui::backend::{Fake, Request};
use nport_ui::{App, Prefill, Screen};

use crate::{click, harness, id, settle, window_text};

fn open_form(fake: &Fake) -> Harness<'static, App> {
    let mut h = harness(fake);
    h.get_by_label("New Tunnel").click();
    settle(&mut h);
    assert_eq!(h.state().screen, Screen::NewTunnel);
    h
}

/// Replaces the text of the input tagged `field` with `text`.
fn type_into(h: &mut Harness<'_, App>, field: &str, text: &str) {
    h.get(id(field)).focus();
    settle(h);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.get(id(field)).type_text(text);
    settle(h);
}

fn value(h: &Harness<'_, App>, field: &str) -> String {
    h.get(id(field)).value().unwrap_or_default()
}

fn value_label(h: &Harness<'_, App>, hook: &str) -> String {
    h.get(id(hook)).value().unwrap_or_default()
}

fn start_enabled(h: &Harness<'_, App>) -> bool {
    !h.get(id("action:start-tunnel"))
        .accesskit_node()
        .is_disabled()
}

#[test]
fn the_form_opens_on_port_3000_with_a_generated_name() {
    let fake = Fake::new();
    let h = open_form(&fake);
    assert_eq!(value(&h, "port"), "3000");
    assert_eq!(value(&h, "subdomain"), "");
    h.get_by_label("A name will be generated for you");
    h.get_by_label("$ nport 3000");
    assert!(start_enabled(&h));
}

#[test]
fn start_is_enabled_only_while_the_form_is_valid() {
    let fake = Fake::new();
    let mut h = open_form(&fake);
    type_into(&mut h, "port", "70000");
    h.get_by_label("Ports run from 1 to 65535");
    assert!(!start_enabled(&h));
    type_into(&mut h, "port", "80.5");
    h.get_by_label("Not a port number");
    assert!(!start_enabled(&h));
    type_into(&mut h, "port", "5173");
    assert!(start_enabled(&h));
    type_into(&mut h, "subdomain", "ab");
    h.get_by_label("Too short — at least 3 characters");
    assert!(!start_enabled(&h));
    type_into(&mut h, "subdomain", "MyApp");
    h.get_by_label("myapp.nport.link");
    // The mirror shows the raw request, not the normalized one.
    h.get_by_label("$ nport 5173 -s MyApp");
    assert!(start_enabled(&h));
}

#[test]
fn a_target_chip_sets_the_port_and_the_inert_ones_do_not() {
    let fake = Fake::new();
    let mut h = open_form(&fake);
    h.get_by_label("localhost:5173").click();
    settle(&mut h);
    assert_eq!(value(&h, "port"), "5173");
    h.get_by_label("127.0.0.1:8080").click();
    settle(&mut h);
    assert_eq!(value(&h, "port"), "5173");
    assert!(
        h.get_by_label("127.0.0.1:8080")
            .accesskit_node()
            .is_disabled()
    );
}

#[test]
fn start_sends_the_trimmed_raw_name_and_lands_on_tunnels_with_the_card() {
    let fake = Fake::new();
    let mut h = open_form(&fake);
    type_into(&mut h, "subdomain", " myapp ");
    click(&mut h, "action:start-tunnel");
    assert!(fake.state().sent.contains(&Request::StartTunnel {
        local_port: 3000,
        subdomain: Some("myapp".into()),
    }));
    assert_eq!(h.state().screen, Screen::Tunnels);
    h.get_by_label("https://myapp.nport.link");
    h.get_by_label("localhost:3000");
    h.get_by_label("starting");
}

#[test]
fn a_blank_name_asks_the_server_to_generate_one() {
    let fake = Fake::new();
    let mut h = open_form(&fake);
    click(&mut h, "action:start-tunnel");
    assert!(fake.state().sent.contains(&Request::StartTunnel {
        local_port: 3000,
        subdomain: None,
    }));
}

#[test]
fn copy_on_start_puts_the_url_on_the_clipboard() {
    let fake = Fake::new();
    let mut h = open_form(&fake);
    type_into(&mut h, "subdomain", "myapp");
    h.get(id("action:start-tunnel")).click();
    let mut copied = Vec::new();
    for _ in 0..4 {
        h.step();
        for command in &h.output().platform_output.commands {
            if let OutputCommand::CopyText(text) = command {
                copied.push(text.clone());
            }
        }
    }
    assert_eq!(copied, ["https://myapp.nport.link"]);
}

#[test]
fn turning_copy_off_copies_nothing() {
    let fake = Fake::new();
    let mut h = open_form(&fake);
    h.get(by().role(Role::Switch).label("Copy URL to clipboard"))
        .click();
    settle(&mut h);
    h.get(id("action:start-tunnel")).click();
    for _ in 0..4 {
        h.step();
        assert!(
            !h.output()
                .platform_output
                .commands
                .iter()
                .any(|c| matches!(c, OutputCommand::CopyText(_)))
        );
    }
    assert_eq!(h.state().screen, Screen::Tunnels);
}

#[test]
fn a_refused_port_says_why_in_the_window_language_and_stays() {
    let fake = Fake::new();
    fake.state().refuse.push((3000, ErrorCode::LocalPortClosed));
    let mut h = open_form(&fake);
    click(&mut h, "action:start-tunnel");
    assert_eq!(h.state().screen, Screen::NewTunnel);
    // The sentence first, the code beneath it for a bug report (D18).
    h.get_by_label("Nothing is running on that port. Start your local server, then try again.");
    h.get_by_label("LOCAL_PORT_CLOSED");
    h.state_mut().shell.lang = nport_ui::i18n::Lang::Vi;
    settle(&mut h);
    h.get_by_label("Không có gì đang chạy ở cổng này. Hãy khởi động server local rồi thử lại.");
    assert!(start_enabled(&h));
    assert!(h.state().shell.rows.is_empty());
}

#[test]
fn cancel_returns_to_tunnels_and_drops_the_prefill() {
    let fake = Fake::new();
    let mut h = open_form(&fake);
    h.get_by_label("Cancel").click();
    settle(&mut h);
    assert_eq!(h.state().screen, Screen::Tunnels);
    assert!(
        fake.state()
            .sent
            .iter()
            .all(|r| !matches!(r, Request::StartTunnel { .. }))
    );
}

#[test]
fn a_history_prefill_fills_the_form_once_and_is_cleared() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    h.state_mut().shell.reopening = Some(Prefill {
        port: "8080".into(),
        subdomain: "ui-lab".into(),
    });
    h.get_by_label("New Tunnel").click();
    settle(&mut h);
    assert_eq!(value(&h, "port"), "8080");
    assert_eq!(value(&h, "subdomain"), "ui-lab");
    assert_eq!(h.state().shell.reopening, None);
    // Leaving by the sidebar and coming back starts blank (spec §9 item 5).
    click(&mut h, "screen:tunnels");
    h.get_by_label("New Tunnel").click();
    settle(&mut h);
    assert_eq!(value(&h, "port"), "3000");
    assert_eq!(value(&h, "subdomain"), "");
}

#[test]
fn unknown_domain_shows_a_dash_suffix() {
    let fake = Fake::new();
    fake.state().limits = None;
    let mut h = open_form(&fake);
    assert_eq!(value_label(&h, "subdomain-suffix"), "—");
    type_into(&mut h, "subdomain", "myapp");
    h.get_by_label("myapp");
}

#[test]
fn the_form_and_mirror_render_real_text() {
    let fake = Fake::new();
    let h = open_form(&fake);
    let text = window_text(&h);
    assert!(text.len() > 200, "{text}");
    for needle in [
        "Forward to",
        "Public subdomain",
        "Options",
        "EQUIVALENT COMMAND",
        "Connection established",
        "Arrives with the inspector",
    ] {
        assert!(text.contains(needle), "{needle} in {text}");
    }
}
