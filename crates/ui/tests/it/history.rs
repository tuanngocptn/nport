use egui_kittest::kittest::Queryable;
use nport_ui::Screen;
use nport_ui::backend::{Fake, Request, Session};
use nport_ui::format::now_ms;
use nport_ui::i18n::{Key, Lang, t};

use crate::{click, harness, id, window_text};

const DAY: u64 = 86_400_000;

fn session(sub: &str, port: u16, requests: Option<u64>, ago: u64) -> Session {
    Session {
        url: format!("https://{sub}.nport.link"),
        subdomain: sub.into(),
        local_port: port,
        local_host: None,
        requests,
        at: u64::try_from(now_ms()).expect("after 1970") - ago,
    }
}

#[test]
fn empty_history_says_so_and_asks_once_per_open() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    click(&mut h, "screen:history");
    h.get_by_label(&t(Lang::En, Key::NothingPinned));
    h.get_by_label(&t(Lang::En, Key::NoTunnelsYet));
    let asks = |fake: &Fake| {
        fake.state()
            .sent
            .iter()
            .filter(|r| **r == Request::ListHistory)
            .count()
    };
    assert_eq!(asks(&fake), 1);
    click(&mut h, "screen:tunnels");
    click(&mut h, "screen:history");
    assert_eq!(asks(&fake), 2);
}

#[test]
fn rows_show_host_port_requests_and_when() {
    let fake = Fake::new();
    fake.state().history = vec![
        session("ui-lab", 3000, Some(1204), 30 * DAY),
        session("admin-preview", 8000, None, 0),
    ];
    let mut h = harness(&fake);
    click(&mut h, "screen:history");
    let text = window_text(&h);
    // In row order: host without scheme, port, requests (unknown is a dash), when.
    assert!(
        text.contains("ui-lab.nport.link :3000 1,204 reqs"),
        "{text}"
    );
    assert!(
        text.contains("admin-preview.nport.link :8000 — Today"),
        "{text}"
    );
    assert!(h.query_by_label("https://ui-lab.nport.link").is_none());
    assert!(window_text(&h).len() > 200, "{}", window_text(&h));
}

#[test]
fn reopen_prefills_new_tunnel_and_navigates_without_starting() {
    let fake = Fake::new();
    fake.state().history = vec![session("demo-acme", 3000, Some(2881), 14 * DAY)];
    let mut h = harness(&fake);
    click(&mut h, "screen:history");
    click(&mut h, "action:reopen-demo-acme");
    assert_eq!(h.state().screen, Screen::NewTunnel);
    // New Tunnel takes the prefill into its form and clears it (D9), so read the form itself.
    assert_eq!(h.get(id("port")).value().as_deref(), Some("3000"));
    assert_eq!(h.get(id("subdomain")).value().as_deref(), Some("demo-acme"));
    assert_eq!(h.state().shell.reopening, None);
    assert!(
        !fake
            .state()
            .sent
            .iter()
            .any(|r| matches!(r, Request::StartTunnel { .. }))
    );
}
