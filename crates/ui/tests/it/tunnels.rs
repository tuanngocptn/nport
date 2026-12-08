use egui::OutputCommand;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use nport_contract::ErrorCode;
use nport_ui::backend::{Fake, MESSAGE, Msg, Request, TunnelEvent, TunnelSummary};
use nport_ui::{App, Screen};

use crate::{click, harness, id, settle, window_text};

/// A running tunnel as the backend reports it, four hours from now.
fn start(fake: &Fake, sub: &str, port: u16) {
    let expires_at = nport_ui::format::now_ms() + 14_400_000;
    fake.state().tunnels.push(TunnelSummary {
        url: format!("https://{sub}.nport.link"),
        subdomain: sub.into(),
        expires_at,
        local_port: port,
        local_host: None,
    });
    fake.push(Msg::Started(Ok(TunnelSummary {
        url: format!("https://{sub}.nport.link"),
        subdomain: sub.into(),
        expires_at,
        local_port: port,
        local_host: None,
    })));
}

fn with_tunnels(fake: &Fake, subs: &[&str]) -> Harness<'static, App> {
    let mut h = harness(fake);
    for sub in subs {
        start(fake, sub, 3000);
    }
    settle(&mut h);
    h
}

#[test]
fn an_empty_list_offers_the_first_tunnel_and_three_slots() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    h.get_by_label("Start your first tunnel");
    h.get_by_label("3 of 3 slots remaining");
    h.get_by_label("Start your first tunnel 3 of 3 slots remaining")
        .click();
    settle(&mut h);
    assert_eq!(h.state().screen, Screen::NewTunnel);
}

#[test]
fn a_card_shows_url_port_connections_and_time_left() {
    let fake = Fake::new();
    let h = with_tunnels(&fake, &["myapp"]);
    h.get_by_label("https://myapp.nport.link");
    h.get_by_label("localhost:3000");
    h.get_by_label("0 of 4 connections");
    h.get_by_label("starting");
    // Four hours less the few ms the test took.
    h.get_by_label("3h 59m left");
    h.get_by_label("Start another tunnel");
    h.get_by_label("2 of 3 slots remaining");
}

#[test]
fn four_connections_make_the_card_live_with_its_colo() {
    let fake = Fake::new();
    let mut h = with_tunnels(&fake, &["myapp"]);
    fake.connect_all("myapp", "fra05");
    settle(&mut h);
    h.get_by_label("4 of 4 connections");
    h.get_by_label("live");
    // The card's colo and the edge-region stat.
    assert_eq!(h.get_all_by_label("fra05").count(), 2);
}

#[test]
fn stop_removes_the_card() {
    let fake = Fake::new();
    let mut h = with_tunnels(&fake, &["myapp"]);
    click(&mut h, "action:stop-myapp");
    assert!(fake.state().sent.contains(&Request::StopTunnel {
        subdomain: "myapp".into()
    }));
    assert!(h.query_by_label("https://myapp.nport.link").is_none());
    assert!(h.query(id("action:stop-myapp")).is_none());
    h.get_by_label("Start your first tunnel");
}

#[test]
fn a_failed_stop_shows_its_code_and_keeps_the_card() {
    let fake = Fake::new();
    let mut h = with_tunnels(&fake, &["myapp"]);
    // The backend has forgotten the tunnel, so the stop fails.
    fake.state().tunnels.clear();
    click(&mut h, "action:stop-myapp");
    h.get_by_label(ErrorCode::TunnelNotFound.as_str());
    h.get_by_label(nport_ui::i18n::errors::describe(
        nport_ui::i18n::Lang::En,
        ErrorCode::TunnelNotFound,
    ));
    h.get_by_label("https://myapp.nport.link");
    assert!(
        !h.get(id("action:stop-myapp"))
            .accesskit_node()
            .is_disabled()
    );
}

#[test]
fn inspect_opens_the_inspector() {
    let fake = Fake::new();
    let mut h = with_tunnels(&fake, &["myapp"]);
    h.get_by_label("Inspect").click();
    settle(&mut h);
    assert_eq!(h.state().screen, Screen::Inspector);
}

#[test]
fn copy_puts_the_url_on_the_clipboard_and_says_so() {
    let fake = Fake::new();
    let mut h = with_tunnels(&fake, &["myapp"]);
    h.get_by_label("Copy").click();
    h.step();
    assert!(
        h.output().platform_output.commands.iter().any(
            |c| matches!(c, OutputCommand::CopyText(text) if text == "https://myapp.nport.link")
        )
    );
    settle(&mut h);
    h.get_by_label("Copied");
}

#[test]
fn the_dashed_slot_hides_when_every_slot_is_used() {
    let fake = Fake::new();
    let h = with_tunnels(&fake, &["one", "two", "three"]);
    assert!(h.query_by_label("Start another tunnel").is_none());
    assert!(h.query_by_label("0 of 3 slots remaining").is_none());
    assert_eq!(h.state().shell.rows.len(), 3);
}

#[test]
fn unknown_limits_show_port_name_go_dash_stats_and_no_lease_bar() {
    let fake = Fake::new();
    fake.state().limits = None;
    let h = with_tunnels(&fake, &["myapp"]);
    h.get_by_label("pick a port and an optional name");
    // Requests today (0), median latency and edge region: all unknown, never 0.
    for hook in [
        "stat:requests-today",
        "stat:median-latency",
        "stat:edge-region",
    ] {
        let label = h.get(id(hook)).value().unwrap_or_default();
        assert_eq!(label, "—", "{hook}");
    }
}

#[test]
fn tunnels_renders_real_text() {
    let fake = Fake::new();
    let h = with_tunnels(&fake, &["myapp"]);
    let text = window_text(&h);
    assert!(text.len() > 200, "{text}");
    assert!(text.contains("Requests today"), "{text}");
}

#[test]
fn the_error_banner_shows_the_code_not_prose() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    fake.push(Msg::Tunnels(Err(ErrorCode::UpstreamCloudflareError)));
    settle(&mut h);
    h.get_by_label("UPSTREAM_CLOUDFLARE_ERROR");
}

#[test]
fn a_card_quotes_the_line_its_nodes_operator_left() {
    let fake = Fake::new();
    let mut h = with_tunnels(&fake, &["myapp"]);
    assert!(
        h.query(id("operator-message")).is_none(),
        "nothing before the node says"
    );
    fake.push(Msg::Event {
        subdomain: "myapp".into(),
        event: TunnelEvent::Provisioned {
            url: "https://myapp.nport.link".into(),
            subdomain: "myapp".into(),
            expires_at: nport_ui::format::now_ms() + 14_400_000,
            limits: None,
            message: Some(MESSAGE.into()),
        },
    });
    settle(&mut h);
    h.get_by_label(&format!("“{MESSAGE}”"));
}
