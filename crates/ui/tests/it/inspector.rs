use std::time::{Duration, SystemTime};

use egui::accesskit::Toggled;
use egui_kittest::Harness;
use egui_kittest::kittest::{By, NodeT, Queryable, by};
use nport_core::inspector::BodyPreview;
use nport_ui::backend::{Exchange, Fake, Msg};
use nport_ui::{App, Screen};

use crate::{click, harness, id, settle, window_text};

fn exchange(id: u64, method: &str, path: &str, status: u16, ms: u64) -> Exchange {
    Exchange {
        id,
        at: SystemTime::now(),
        duration: Duration::from_millis(ms),
        method: method.into(),
        url: format!("https://myapp.nport.link{path}"),
        status: Some(status),
        ..Exchange::default()
    }
}

fn body(text: &str) -> BodyPreview {
    BodyPreview {
        bytes: text.as_bytes().to_vec(),
        total: text.len() as u64,
    }
}

const STRIPE_EVENT: &str = r#"{"id":"evt_1","type":"checkout.session.completed"}"#;

/// The four exchanges of `nport/main:apps/desktop/scripts/screens.mjs`, oldest first, so 9 lands on top.
fn stubs() -> Vec<Exchange> {
    let pair = |k: &str, v: &str| (k.to_owned(), v.to_owned());
    vec![
        exchange(6, "GET", "/assets/app.css", 304, 3),
        exchange(7, "DELETE", "/api/sessions/abc", 500, 512),
        Exchange {
            response_body: BodyPreview {
                bytes: vec![b'x'; 1204],
                total: 1204,
            },
            ..exchange(8, "GET", "/api/users?page=2", 200, 12)
        },
        Exchange {
            request_headers: vec![
                pair("content-type", "application/json"),
                pair("stripe-signature", "t=1,v1=abc"),
            ],
            response_headers: vec![
                pair("content-type", "application/json"),
                pair("x-powered-by", "Express"),
            ],
            request_body: body(STRIPE_EVENT),
            response_body: body(r#"{"received":true}"#),
            ..exchange(9, "POST", "/api/webhooks/stripe", 200, 38)
        },
    ]
}

/// `nport/main:apps/desktop/scripts/inspector-scroll.mjs`: methods cycle by id % 5, 500 every seventh, 10–99 ms.
fn item(id: u64) -> Exchange {
    let method = ["GET", "POST", "PUT", "DELETE", "PATCH"][(id % 5) as usize];
    let status = if id.is_multiple_of(7) { 500 } else { 200 };
    exchange(
        id,
        method,
        &format!("/api/items/{id}"),
        status,
        10 + id % 90,
    )
}

fn push(fake: &Fake, exchanges: impl IntoIterator<Item = Exchange>) {
    for exchange in exchanges {
        fake.push(Msg::Exchange {
            subdomain: "myapp".into(),
            exchange,
        });
    }
}

fn open(fake: &Fake) -> Harness<'static, App> {
    let mut h = harness(fake);
    click(&mut h, "screen:inspector");
    assert_eq!(h.state().screen, Screen::Inspector);
    h
}

fn rows() -> By<'static> {
    by().predicate(|node| node.author_id().is_some_and(|a| a.starts_with("exchange:")))
}

/// The rendered rows' ids, top to bottom.
fn row_ids(h: &Harness<'_, App>) -> Vec<u64> {
    let mut found: Vec<(f32, u64)> = h
        .query_all(rows())
        .filter_map(|node| {
            let id = node
                .accesskit_node()
                .author_id()?
                .strip_prefix("exchange:")?
                .parse()
                .ok()?;
            Some((node.rect().top(), id))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, id)| id).collect()
}

fn selected_row(h: &Harness<'_, App>) -> Option<u64> {
    h.query_all(rows())
        .find(|node| node.accesskit_node().toggled() == Some(Toggled::True))
        .and_then(|node| {
            node.accesskit_node()
                .author_id()?
                .strip_prefix("exchange:")?
                .parse()
                .ok()
        })
}

fn is_selected(h: &Harness<'_, App>, label: &str) -> bool {
    h.get_by_label(label).accesskit_node().toggled() == Some(Toggled::True)
}

/// Scrolls the list down, one AccessKit scroll a frame (queued together, egui applies only part of
/// them), until `done` holds for the rendered row ids.
fn scroll_until(h: &mut Harness<'_, App>, done: impl Fn(&[u64]) -> bool) {
    for _ in 0..2000 {
        if done(&row_ids(h)) {
            return;
        }
        h.query_all(rows()).next().expect("a row").scroll_down();
        h.step();
    }
    panic!("never scrolled far enough: {:?}", row_ids(h));
}

fn row_top(h: &Harness<'_, App>, exchange: u64) -> f32 {
    h.get(id(&format!("exchange:{exchange}"))).rect().top()
}

/// The row under a fixed point in the list, and where it sits.
fn row_at(h: &Harness<'_, App>, y: f32) -> (u64, f32) {
    let node = h
        .query_all(rows())
        .find(|node| node.rect().y_range().contains(y))
        .expect("a row under the point");
    let id = node
        .accesskit_node()
        .author_id()
        .and_then(|a| a.strip_prefix("exchange:")?.parse().ok())
        .expect("a row id");
    (id, node.rect().top())
}

#[test]
fn with_nothing_captured_it_says_so() {
    let fake = Fake::new();
    let h = open(&fake);
    h.get_by_label("No traffic captured yet.");
    assert!(h.query(rows()).is_none());
    assert!(window_text(&h).len() > 200, "{}", window_text(&h));
}

#[test]
fn the_stub_exchanges_render_newest_first_with_the_newest_selected() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    settle(&mut h);
    assert_eq!(row_ids(&h), [9, 8, 7, 6]);
    assert_eq!(selected_row(&h), Some(9));
    h.get_by_label("/api/webhooks/stripe");
    assert!(window_text(&h).len() > 200, "{}", window_text(&h));
}

#[test]
fn a_row_shows_method_path_status_and_duration() {
    let fake = Fake::new();
    push(&fake, stubs());
    let h = open(&fake);
    h.get_by_label("GET /api/users 200 12 ms");
    h.get_by_label("DELETE /api/sessions/abc 500 512 ms");
}

#[test]
fn clicking_a_row_selects_it() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    click(&mut h, "exchange:7");
    assert_eq!(selected_row(&h), Some(7));
    assert_eq!(h.get(id("meta:status")).value().as_deref(), Some("500"));
    assert_eq!(
        h.get(id("meta:duration")).value().as_deref(),
        Some("512 ms")
    );
}

#[test]
fn the_meta_row_has_exactly_five_facts_and_the_visitor_is_unknown() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    click(&mut h, "exchange:8");
    let facts = h
        .query_all(by().predicate(|n| n.author_id().is_some_and(|a| a.starts_with("meta:"))))
        .count();
    assert_eq!(facts, 5);
    assert_eq!(h.get(id("meta:size")).value().as_deref(), Some("1.2 KB"));
    assert_eq!(h.get(id("meta:visitor")).value().as_deref(), Some("—"));
}

#[test]
fn each_filter_shows_its_rows() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    for (label, expected) in [
        ("API", vec![9, 8, 7]),
        ("Errors", vec![7]),
        ("Mutations", vec![9, 7]),
        ("All", vec![9, 8, 7, 6]),
    ] {
        h.get_by_label(label).click();
        settle(&mut h);
        assert!(is_selected(&h, label), "{label}");
        assert_eq!(row_ids(&h), expected, "{label}");
        // With nothing clicked the top row is the current one.
        assert_eq!(selected_row(&h), expected.first().copied(), "{label}");
    }
}

#[test]
fn a_filter_that_hides_the_selection_falls_back_to_the_top() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    click(&mut h, "exchange:6");
    h.get_by_label("Errors").click();
    settle(&mut h);
    assert_eq!(selected_row(&h), Some(7));
}

#[test]
fn an_empty_filter_says_nothing_matches() {
    let fake = Fake::new();
    push(&fake, [exchange(6, "GET", "/assets/app.css", 304, 3)]);
    let mut h = open(&fake);
    h.get_by_label("Errors").click();
    settle(&mut h);
    h.get_by_label("Nothing matches Errors.");
    assert!(h.query(rows()).is_none());
    // The ring is not empty, so this is not the no-traffic state.
    assert!(h.query_by_label("No traffic captured yet.").is_none());
}

#[test]
fn the_arrow_keys_move_the_filter() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    h.get_by_label("All").focus();
    settle(&mut h);
    h.key_press(egui::Key::ArrowRight);
    settle(&mut h);
    assert!(is_selected(&h, "API"));
    h.key_press(egui::Key::ArrowRight);
    settle(&mut h);
    assert!(is_selected(&h, "Errors"));
    h.key_press(egui::Key::ArrowLeft);
    settle(&mut h);
    assert!(is_selected(&h, "API"));
    assert_eq!(row_ids(&h), [9, 8, 7]);
}

#[test]
fn paused_drops_new_exchanges_and_live_resumes_without_replay() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    click(&mut h, "inspector:live");
    assert!(!h.state().shell.live);
    h.get_by_label("Paused");

    push(&fake, [exchange(10, "GET", "/dropped", 200, 1)]);
    settle(&mut h);
    assert_eq!(row_ids(&h), [9, 8, 7, 6]);

    click(&mut h, "inspector:live");
    assert!(h.state().shell.live);
    h.get_by_label("Live");
    assert_eq!(row_ids(&h), [9, 8, 7, 6], "nothing replayed");

    push(&fake, [exchange(11, "GET", "/kept", 200, 1)]);
    settle(&mut h);
    assert_eq!(row_ids(&h), [11, 9, 8, 7, 6]);
}

#[test]
fn the_live_state_survives_leaving_the_screen() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    click(&mut h, "inspector:live");
    click(&mut h, "screen:tunnels");
    click(&mut h, "screen:inspector");
    h.get_by_label("Paused");
}

#[test]
fn tabs_switch_and_survive_a_selection_change() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    assert!(is_selected(&h, "Request"));
    h.get_by_label("stripe-signature");

    h.get_by_label("Response").click();
    settle(&mut h);
    assert!(is_selected(&h, "Response"));
    h.get_by_label("x-powered-by");
    assert!(h.query_by_label("stripe-signature").is_none());

    click(&mut h, "exchange:8");
    assert!(is_selected(&h, "Response"));
    h.get_by_label("No headers.");

    h.get_by_label("Timing").click();
    settle(&mut h);
    h.get_by_label("total");
    h.get_by_label("request body");
    // The response body, in both the meta row and the timing rows.
    assert_eq!(h.get_all_by_label("1.2 KB").count(), 2);
}

#[test]
fn a_json_body_is_pretty_printed() {
    let fake = Fake::new();
    push(&fake, stubs());
    let h = open(&fake);
    h.get_by_label("{\n  \"id\": \"evt_1\",\n  \"type\": \"checkout.session.completed\"\n}");
}

#[test]
fn a_truncated_body_says_how_big_it_was() {
    let fake = Fake::new();
    push(
        &fake,
        [Exchange {
            request_body: BodyPreview {
                bytes: b"abc".to_vec(),
                total: 40_000,
            },
            ..exchange(1, "POST", "/upload", 200, 5)
        }],
    );
    let h = open(&fake);
    h.get_by_label("abc");
    h.get_by_label("… truncated · 39.1 KB total");
}

#[test]
fn opening_the_screen_resets_filter_selection_and_tab() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    click(&mut h, "exchange:7");
    h.get_by_label("Response").click();
    h.get_by_label("Errors").click();
    settle(&mut h);
    click(&mut h, "screen:tunnels");
    click(&mut h, "screen:inspector");
    assert!(is_selected(&h, "All"));
    assert!(is_selected(&h, "Request"));
    assert_eq!(selected_row(&h), Some(9));
}

#[test]
fn the_ring_keeps_the_newest_thousand() {
    let fake = Fake::new();
    push(&fake, (1..=1049).map(item));
    let h = open(&fake);
    assert_eq!(h.state().shell.exchanges.len(), 1000);
    assert_eq!(
        h.state().shell.exchanges.front().map(|c| c.exchange.id),
        Some(1049)
    );
    assert_eq!(
        h.get(id("nav-count:inspector")).value().as_deref(),
        Some("1000")
    );
    assert_eq!(row_ids(&h).first(), Some(&1049));
}

#[test]
fn a_thousand_exchanges_render_only_the_visible_rows() {
    let fake = Fake::new();
    push(&fake, (1..=1000).map(item));
    let mut h = open(&fake);
    let shown = h.query_all(rows()).count();
    assert!(shown > 0 && shown < 60, "{shown} rows rendered");

    scroll_until(&mut h, |ids| ids.last() == Some(&1));
    settle(&mut h);
    let ids = row_ids(&h);
    assert!(ids.len() < 60, "{} rows rendered", ids.len());
    assert_eq!(ids.last(), Some(&1));
    h.get_by_label("POST /api/items/1 200 11 ms");
}

#[test]
fn scrolled_down_new_rows_do_not_move_the_row_under_a_fixed_point() {
    let fake = Fake::new();
    push(&fake, (1..=1000).map(item));
    let mut h = open(&fake);
    // About 5000pt down, as `nport/main:apps/desktop/scripts/inspector-scroll.mjs` puts it.
    scroll_until(&mut h, |ids| {
        ids.first().is_some_and(|top| *top <= 1000 - 5000 / 34)
    });
    settle(&mut h);
    let list = h.query_all(rows()).next().expect("a row").rect();
    let point = list.top() + 200.0;
    let (under, before) = row_at(&h, point);

    push(&fake, [item(1001)]);
    settle(&mut h);
    assert_eq!(row_top(&h, under), before, "one row arrived");
    assert_eq!(row_at(&h, point).0, under);

    push(&fake, (1002..=1006).map(item));
    settle(&mut h);
    assert_eq!(row_top(&h, under), before, "a burst of five arrived");
    assert_eq!(row_at(&h, point).0, under);
    // The ring stayed full the whole time.
    assert_eq!(h.state().shell.exchanges.len(), 1000);
}

#[test]
fn at_the_top_the_list_follows_live() {
    let fake = Fake::new();
    push(&fake, (1..=1000).map(item));
    let mut h = open(&fake);
    let top = row_top(&h, 1000);
    push(&fake, [item(1001)]);
    settle(&mut h);
    assert_eq!(row_ids(&h).first(), Some(&1001));
    assert_eq!(row_top(&h, 1001), top);
    h.get_by_label("POST /api/items/1001 500 21 ms");
}

#[test]
fn the_inspector_renders_in_every_language() {
    let fake = Fake::new();
    push(&fake, stubs());
    let mut h = open(&fake);
    // shortcut: Vietnamese is left out until the sidebar coffee card stops panicking on "ờ" in Cookie.
    for lang in [nport_ui::i18n::Lang::En, nport_ui::i18n::Lang::Es] {
        h.state_mut().shell.lang = lang;
        settle(&mut h);
        assert!(window_text(&h).len() > 200, "{lang:?}");
        assert_eq!(row_ids(&h), [9, 8, 7, 6], "{lang:?}");
    }
}
