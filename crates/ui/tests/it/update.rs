use nport_ui::backend::{Fake, Request, TunnelSummary};
use nport_ui::update::Status;

use crate::{harness, settle, window_text};

fn ready() -> Status {
    Status::Ready {
        version: "3.1.0".into(),
    }
}

fn installs(fake: &Fake) -> usize {
    let s = fake.state();
    s.sent
        .iter()
        .filter(|r| **r == Request::InstallUpdate)
        .count()
}

#[test]
fn startup_checks_for_an_update_once() {
    let fake = Fake::new();
    let mut h = harness(&fake);
    settle(&mut h);
    let s = fake.state();
    let checks = s.sent.iter().filter(|r| **r == Request::CheckUpdate);
    assert_eq!(checks.count(), 1, "{:?}", s.sent);
}

#[test]
fn a_build_that_does_not_update_itself_says_nothing_and_installs_nothing() {
    let fake = Fake::new();
    let h = harness(&fake);
    assert!(!window_text(&h).contains("Up to date"));
    assert_eq!(installs(&fake), 0);
}

#[test]
fn a_ready_update_waits_while_a_tunnel_runs() {
    let fake = Fake::new();
    fake.state().update = ready();
    fake.state().tunnels.push(TunnelSummary {
        url: "https://myapp.nport.link".into(),
        subdomain: "myapp".into(),
        expires_at: nport_ui::format::now_ms() + 14_400_000,
        local_port: 3000,
        local_host: None,
    });
    let mut h = harness(&fake);
    settle(&mut h);
    assert_eq!(installs(&fake), 0);
    assert!(
        window_text(&h).contains("3.1.0 installs when tunnels stop"),
        "{}",
        window_text(&h)
    );
}

#[test]
fn a_ready_update_installs_itself_once_no_tunnel_runs() {
    let fake = Fake::new();
    fake.state().update = ready();
    let mut h = harness(&fake);
    settle(&mut h);
    assert_eq!(installs(&fake), 1);
    assert!(
        window_text(&h).contains("Installing 3.1.0"),
        "{}",
        window_text(&h)
    );
}

#[test]
fn a_package_managed_copy_announces_the_update_and_installs_nothing() {
    let fake = Fake::new();
    fake.state().update = Status::Managed {
        version: "3.1.0".into(),
    };
    let mut h = harness(&fake);
    settle(&mut h);
    assert_eq!(installs(&fake), 0);
    assert!(
        window_text(&h).contains("3.1.0 is out"),
        "{}",
        window_text(&h)
    );
}

#[test]
fn an_up_to_date_build_says_so() {
    let fake = Fake::new();
    fake.state().update = Status::UpToDate;
    let h = harness(&fake);
    assert!(window_text(&h).contains("Up to date"));
}
