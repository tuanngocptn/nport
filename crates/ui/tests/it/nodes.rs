use egui_kittest::kittest::{NodeT, Queryable};
use nport_ui::backend::{Config, ErrorCode, Fake, MESSAGE, NodeListResponse, Request};
use nport_ui::i18n::{Key, Lang, t};

use crate::{click, harness, id, settle, window_text};

fn opened(fake: &Fake) -> egui_kittest::Harness<'static, nport_ui::App> {
    let mut h = harness(fake);
    click(&mut h, "screen:nodes");
    h
}

#[test]
fn lists_every_node_and_offers_no_preference_for_one_that_is_down() {
    let fake = Fake::new();
    let h = opened(&fake);
    h.get(id("directory-state:listed"));
    for node in ["hk1", "fra1", "syd1"] {
        h.get(id(&format!("action:prefer-{node}")));
    }
    // Each server is titled by its domain, not an operator-chosen name (ADR-0111).
    assert!(
        h.get_all_by_label("nport.link").count() >= 3,
        "{}",
        window_text(&h)
    );
    h.get_by_label("https://api.fra.nport.link");
    // The three numbers: two online, 380 − 47 free, the best ping.
    assert!(
        h.get_all_by_label("2").count() >= 2,
        "the stat and the nav count"
    );
    h.get_by_label("333");
    // The best ping and the two reachable rows; the node that is down is never pinged.
    assert_eq!(
        h.get_all_by_label("42 ms").count(),
        3,
        "{}",
        window_text(&h)
    );
    h.get_by_label("41 of 190");
    let offline = h.get(id("action:prefer-syd1"));
    assert_eq!(offline.accesskit_node().label().as_deref(), Some("Offline"));
    assert!(offline.accesskit_node().is_disabled());
    assert!(
        !h.get(id("action:prefer-hk1"))
            .accesskit_node()
            .is_disabled()
    );
    assert!(window_text(&h).len() > 200, "{}", window_text(&h));
}

#[test]
fn an_unreachable_directory_says_so_and_shows_dashes() {
    let fake = Fake::new();
    fake.state().nodes = Err(ErrorCode::NodeUnreachable);
    let h = opened(&fake);
    h.get(id("directory-state:unreachable"));
    h.get_by_label(&t(Lang::En, Key::NodesUnreachable));
    assert!(h.query_by_label(&t(Lang::En, Key::NodesNone)).is_none());
    assert!(h.query_by_label("hk1").is_none());
}

#[test]
fn an_empty_directory_is_not_a_failure() {
    let fake = Fake::new();
    fake.state().nodes = Ok(NodeListResponse {
        network: None,
        nodes: Vec::new(),
        refresh_after_ms: 300_000,
    });
    let h = opened(&fake);
    h.get(id("directory-state:empty"));
    h.get_by_label(&t(Lang::En, Key::NodesNone));
    assert!(
        h.query_by_label(&t(Lang::En, Key::NodesUnreachable))
            .is_none()
    );
}

#[test]
fn prefer_writes_node_into_the_whole_config() {
    let fake = Fake::new();
    fake.state().settings = Config {
        backend: Some("http://localhost:8787".into()),
        lang: Some("en".into()),
        port: Some(3000),
        ..Config::default()
    };
    let mut h = opened(&fake);
    click(&mut h, "action:prefer-hk1");
    let written = fake.state().settings.clone();
    assert_eq!(written.node.as_deref(), Some("hk1"));
    assert_eq!(written.backend.as_deref(), Some("http://localhost:8787"));
    assert_eq!(written.lang.as_deref(), Some("en"));
    assert_eq!(written.port, Some(3000));
    // The badge and the button.
    assert_eq!(h.get_all_by_label("Preferred").count(), 2);
    assert_eq!(
        h.get(id("action:prefer-hk1"))
            .accesskit_node()
            .label()
            .as_deref(),
        Some("Preferred")
    );

    // Clicking the preferred node un-prefers it, again as a whole-file write.
    click(&mut h, "action:prefer-hk1");
    let written = fake.state().settings.clone();
    assert_eq!(written.node, None);
    assert_eq!(written.backend.as_deref(), Some("http://localhost:8787"));
}

#[test]
fn preferring_a_node_keeps_every_rows_button_in_the_same_column() {
    let fake = Fake::new();
    let mut h = opened(&fake);
    click(&mut h, "action:prefer-hk1");
    // hk1 shows "Preferred", fra1 "Prefer", syd1 (down) the offline label: one column for all.
    let rects: Vec<_> = ["hk1", "fra1", "syd1"]
        .map(|node| h.get(id(&format!("action:prefer-{node}"))).rect())
        .into();
    for rect in &rects[1..] {
        assert_eq!(rect.x_range(), rects[0].x_range());
    }
}

#[test]
fn search_narrows_the_server_list() {
    let fake = Fake::new();
    let mut h = opened(&fake);
    h.get(id("node-search")).focus();
    settle(&mut h);
    h.get(id("node-search")).type_text("api.fra");
    settle(&mut h);
    h.get(id("action:prefer-fra1"));
    assert!(h.query(id("action:prefer-hk1")).is_none());
    h.get(id("node-search")).type_text("zzz");
    settle(&mut h);
    h.get_by_label("No server matches");
    assert!(h.query(id("action:prefer-fra1")).is_none());
}

#[test]
fn the_preferred_node_is_read_from_the_config_on_open() {
    let fake = Fake::new();
    fake.state().settings.node = Some("fra1".into());
    let h = opened(&fake);
    assert_eq!(
        h.get(id("action:prefer-fra1"))
            .accesskit_node()
            .label()
            .as_deref(),
        Some("Preferred")
    );
}

#[test]
fn recheck_all_fetches_the_directory_again() {
    let fake = Fake::new();
    let mut h = opened(&fake);
    let fetches = |fake: &Fake| {
        fake.state()
            .sent
            .iter()
            .filter(|r| **r == Request::ListNodes)
            .count()
    };
    assert_eq!(fetches(&fake), 1);
    fake.state().nodes = Err(ErrorCode::NodeUnreachable);
    click(&mut h, "action:recheck-nodes");
    assert_eq!(fetches(&fake), 2);
    // A failed refresh after a success reports unreachable, not the stale list.
    h.get(id("directory-state:unreachable"));
}

#[test]
fn recheck_all_moves_the_sidebar_count_and_meter_too() {
    let fake = Fake::new();
    let mut h = opened(&fake);
    assert_eq!(h.get(id("nav-count:nodes")).value().as_deref(), Some("2"));
    if let Ok(list) = &mut fake.state().nodes {
        let network = list.network.as_mut().expect("the fake lists a network");
        network.nodes_online = 3;
        network.active_tunnels = 60;
    }
    click(&mut h, "action:recheck-nodes");
    assert_eq!(h.get(id("nav-count:nodes")).value().as_deref(), Some("3"));
    h.get_by_label("60 of 380");
}

#[test]
fn the_node_guide_opens_on_the_site_in_the_windows_language() {
    let fake = Fake::new();
    let mut h = opened(&fake);
    h.state_mut().shell.lang = Lang::Vibe;
    h.run();
    h.get(id("action:run-node-guide")).click();
    let mut urls = Vec::new();
    for _ in 0..4 {
        h.step();
        for command in &h.output().platform_output.commands {
            if let egui::OutputCommand::OpenUrl(open) = command {
                urls.push(open.url.clone());
            }
        }
    }
    assert_eq!(urls, ["https://nport.link/vibe/docs/operator"]);
}

#[test]
fn the_run_a_node_card_comes_first() {
    let fake = Fake::new();
    let h = opened(&fake);
    // It is first so people see it: above the stat grid, the head row and the node list.
    let card = h.get(id("action:run-node-guide")).rect().top();
    for below in ["action:recheck-nodes", "action:prefer-hk1"] {
        let top = h.get(id(below)).rect().top();
        assert!(
            card < top,
            "run-node-guide top {card} should be above {below} top {top}\n{}",
            window_text(&h)
        );
    }
}

#[test]
fn a_node_row_quotes_its_operators_line_and_only_its_own() {
    let fake = Fake::new();
    let h = opened(&fake);
    // Only hk1's operator left one in the fake directory.
    assert_eq!(
        h.get_all_by_label(&format!("“{MESSAGE}”")).count(),
        1,
        "{}",
        window_text(&h)
    );
}
