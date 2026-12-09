use egui::accesskit::Role;
use egui::{Key, Modifiers, OutputCommand};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable, by};
use nport_contract::ErrorCode;
use nport_ui::backend::{Config, Fake, Msg, Request};
use nport_ui::{App, Prefill, Screen};

use crate::{click, harness, id, settle, window_text};

fn open_form(fake: &Fake) -> Harness<'static, App> {
    let mut h = harness(fake);
    h.get_by_label("New tunnel").click();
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

/// Empties `field`, as a user selecting all and deleting would.
fn clear(h: &mut Harness<'_, App>, field: &str) {
    h.get(id(field)).focus();
    settle(h);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.key_press(Key::Backspace);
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
fn the_form_opens_on_port_3000_with_a_name_already_suggested() {
    let fake = Fake::new();
    let h = open_form(&fake);
    assert_eq!(value(&h, "port"), "3000");
    // Shown before Start, so the URL is known up front.
    let name = value(&h, "subdomain");
    assert_eq!(name.len(), 13, "{name}");
    h.get_by_label(&format!("$ nport 3000 -s {name} --node hk1"));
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
    h.get_by_label("Too short: at least 3 characters");
    assert!(!start_enabled(&h));
    type_into(&mut h, "subdomain", "MyApp");
    h.get_by_label("myapp.nport.link");
    // The mirror shows the raw request, not the normalized one.
    h.get_by_label("$ nport 5173 -s MyApp --node hk1");
    assert!(start_enabled(&h));
}

#[test]
fn a_target_chip_sets_the_host_and_the_port() {
    let fake = Fake::new();
    let mut h = open_form(&fake);
    h.get_by_label("127.0.0.1:8080").click();
    settle(&mut h);
    assert_eq!(
        (value(&h, "host"), value(&h, "port")),
        ("127.0.0.1".into(), "8080".into())
    );
    // A this-machine chip clears the host back to the default.
    h.get_by_label("localhost:5173").click();
    settle(&mut h);
    assert_eq!(
        (value(&h, "host"), value(&h, "port")),
        (String::new(), "5173".into())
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
        local_host: None,
        backend: Some("https://gw.nport.link".into()),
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
    clear(&mut h, "subdomain");
    h.get_by_label("You'll get a generated name");
    h.get_by_label("$ nport 3000 --node hk1");
    click(&mut h, "action:start-tunnel");
    assert!(fake.state().sent.contains(&Request::StartTunnel {
        local_port: 3000,
        local_host: None,
        backend: Some("https://gw.nport.link".into()),
        subdomain: None,
    }));
}

#[test]
fn another_host_is_typed_or_picked_and_reaches_the_command_the_request_and_the_card() {
    let fake = Fake::new();
    let mut h = open_form(&fake);
    h.get_by_label("192.168.1.42:80").click();
    settle(&mut h);
    assert_eq!(value(&h, "host"), "192.168.1.42");
    let name = value(&h, "subdomain");
    h.get_by_label(&format!(
        "$ nport 80 --host 192.168.1.42 -s {name} --node hk1"
    ));
    type_into(&mut h, "host", "10.0.0.7");
    click(&mut h, "action:start-tunnel");
    assert!(fake.state().sent.contains(&Request::StartTunnel {
        local_port: 80,
        local_host: Some("10.0.0.7".into()),
        backend: Some("https://gw.nport.link".into()),
        subdomain: Some(name),
    }));
    h.get_by_label("10.0.0.7:80");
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
    h.get_by_label("Chưa có gì chạy trên port này. Bật server local lên rồi thử lại.");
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
        host: String::new(),
        subdomain: "ui-lab".into(),
    });
    h.get_by_label("New tunnel").click();
    settle(&mut h);
    assert_eq!(value(&h, "port"), "8080");
    assert_eq!(value(&h, "subdomain"), "ui-lab");
    assert_eq!(h.state().shell.reopening, None);
    // Leaving by the sidebar and coming back starts fresh, with a new suggestion (spec §9 item 5).
    click(&mut h, "screen:tunnels");
    h.get_by_label("New tunnel").click();
    settle(&mut h);
    assert_eq!(value(&h, "port"), "3000");
    assert_eq!(value(&h, "subdomain").len(), 13);
}

#[test]
fn unknown_domain_shows_a_dash_suffix() {
    let fake = Fake::new();
    fake.state().limits = None;
    // And no directory either: with one, its first node's domain would be shown instead.
    fake.state().nodes = Err(ErrorCode::CapacityExhausted);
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

#[test]
fn the_domain_dropdown_lists_the_directory_and_picking_a_node_pins_it() {
    let fake = Fake::new();
    if let Ok(directory) = fake.state().nodes.as_mut() {
        for node in &mut directory.nodes {
            if node.id != "hk1" {
                node.domain = format!("{}.nport.link", node.id);
            }
        }
    }
    let mut h = open_form(&fake);
    clear(&mut h, "subdomain");
    // Every ping ties, so the first listed wins.
    h.get_by_label("$ nport 3000 --node hk1");
    h.get(id("subdomain-suffix")).click();
    settle(&mut h);
    // `syd1` is down, so it is not offered.
    assert!(h.query_by_label(".syd1.nport.link").is_none());
    h.get_by_label(".fra1.nport.link").click();
    settle(&mut h);
    h.get_by_label("$ nport 3000 --node fra1");
    click(&mut h, "action:start-tunnel");
    assert!(fake.state().sent.contains(&Request::StartTunnel {
        local_port: 3000,
        local_host: None,
        subdomain: None,
        backend: Some("https://api.fra.nport.link".into()),
    }));
}

/// The fake directory with a domain per node, so each is its own row in the dropdown.
fn split_domains(fake: &Fake) {
    if let Ok(directory) = fake.state().nodes.as_mut() {
        for node in &mut directory.nodes {
            if node.id != "hk1" {
                node.domain = format!("{}.nport.link", node.id);
            }
        }
    }
}

#[test]
fn the_domain_dropdown_filters_by_search_and_closes_on_a_pick() {
    let fake = Fake::new();
    split_domains(&fake);
    let mut h = open_form(&fake);
    clear(&mut h, "subdomain");
    h.get(id("subdomain-suffix")).click();
    settle(&mut h);
    let item = |h: &Harness<'_, App>, label: &str| {
        h.get_all_by_label(label)
            .any(|n| n.accesskit_node().role() == Role::MenuItem)
    };
    assert!(item(&h, ".nport.link") && item(&h, ".fra1.nport.link"));
    // Typing in the box keeps the list open and narrows it.
    type_into(&mut h, "domain-search", "FRA");
    assert!(item(&h, ".fra1.nport.link"));
    assert!(!item(&h, ".nport.link"));
    type_into(&mut h, "domain-search", "nothing-like-this");
    h.get_by_label("No server matches");
    type_into(&mut h, "domain-search", "fra1");
    h.get_all_by_label(".fra1.nport.link")
        .find(|n| n.accesskit_node().role() == Role::MenuItem)
        .expect("the filtered row")
        .click();
    settle(&mut h);
    assert!(h.query(id("domain-search")).is_none());
    h.get_by_label("$ nport 3000 --node fra1");
}

#[test]
fn the_preferred_node_is_the_default_domain_whatever_the_ping() {
    let fake = Fake::new();
    split_domains(&fake);
    fake.state().settings = Config {
        node: Some("fra1".into()),
        ..Config::default()
    };
    let mut h = open_form(&fake);
    fake.push(Msg::Ping {
        url: "https://gw.nport.link".into(),
        ms: Some(5),
    });
    settle(&mut h);
    clear(&mut h, "subdomain");
    assert_eq!(value_label(&h, "subdomain-suffix"), ".fra1.nport.link");
    h.get_by_label("$ nport 3000 --node fra1");
}

#[test]
fn the_default_skips_a_busy_node_even_when_it_is_fastest() {
    let fake = Fake::new();
    split_domains(&fake);
    if let Ok(directory) = fake.state().nodes.as_mut() {
        let fra1 = directory
            .nodes
            .iter_mut()
            .find(|n| n.id == "fra1")
            .expect("fra1");
        fra1.active_tunnels = Some(183);
        fra1.max_active_tunnels = Some(200);
    }
    let mut h = open_form(&fake);
    fake.push(Msg::Ping {
        url: "https://api.fra.nport.link".into(),
        ms: Some(10),
    });
    fake.push(Msg::Ping {
        url: "https://gw.nport.link".into(),
        ms: Some(80),
    });
    settle(&mut h);
    clear(&mut h, "subdomain");
    h.get_by_label("$ nport 3000 --node hk1");
}

#[test]
fn without_a_preference_the_lowest_ping_is_the_default_domain() {
    let fake = Fake::new();
    split_domains(&fake);
    let mut h = open_form(&fake);
    fake.push(Msg::Ping {
        url: "https://api.fra.nport.link".into(),
        ms: Some(10),
    });
    settle(&mut h);
    clear(&mut h, "subdomain");
    h.get_by_label("$ nport 3000 --node fra1");
    // A node that stops answering is no longer the fastest.
    fake.push(Msg::Ping {
        url: "https://api.fra.nport.link".into(),
        ms: None,
    });
    settle(&mut h);
    h.get_by_label("$ nport 3000 --node hk1");
}

#[test]
fn a_self_hosted_domain_outside_the_directory_stays_the_default_and_pins_nothing() {
    let fake = Fake::new();
    if let Some(limits) = fake.state().limits.as_mut() {
        limits.domain = Some("example.test".into());
    }
    let mut h = open_form(&fake);
    clear(&mut h, "subdomain");
    h.get_by_label("$ nport 3000");
    click(&mut h, "action:start-tunnel");
    assert!(fake.state().sent.contains(&Request::StartTunnel {
        local_port: 3000,
        local_host: None,
        subdomain: None,
        backend: None,
    }));
}

#[test]
fn each_domain_in_the_dropdown_says_its_servers_limits() {
    let fake = Fake::new();
    if let Ok(directory) = fake.state().nodes.as_mut() {
        for node in &mut directory.nodes {
            if node.id == "fra1" {
                node.domain = "fra1.nport.link".into();
                // No time limit on this one (ADR-0110).
                node.tunnel_duration_ms = Some(0);
            }
        }
    }
    let mut h = open_form(&fake);
    h.get(id("subdomain-suffix")).click();
    settle(&mut h);
    // The menu row, not the suffix segment that names the current pick the same way.
    let description = |label: &str| {
        h.get_all_by_label(label)
            .find(|n| n.accesskit_node().role() == egui::accesskit::Role::MenuItem)
            .and_then(|n| n.accesskit_node().description().map(|d| d.to_string()))
    };
    assert_eq!(
        description(".nport.link").as_deref(),
        Some("4h per tunnel · 3 at once · 20 per hour")
    );
    assert_eq!(
        description(".fra1.nport.link").as_deref(),
        Some("no time limit · 3 at once · 20 per hour")
    );
}
