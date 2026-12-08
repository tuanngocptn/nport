use std::time::Duration;

use nport_contract::ErrorCode;

use super::*;
use crate::backend::ShutdownReason;

fn summary(sub: &str, port: u16) -> TunnelSummary {
    TunnelSummary {
        url: format!("https://{sub}.nport.link"),
        subdomain: sub.into(),
        expires_at: 1_000,
        local_port: port,
        local_host: None,
    }
}

fn provisioned(sub: &str) -> TunnelEvent {
    TunnelEvent::Provisioned {
        url: format!("https://{sub}.nport.link"),
        subdomain: sub.into(),
        expires_at: 1_000,
        limits: None,
        message: None,
    }
}

fn up(colo: &str) -> TunnelEvent {
    TunnelEvent::ConnectionUp {
        index: 0,
        colo: colo.into(),
    }
}

const LOST: TunnelEvent = TunnelEvent::ConnectionLost { index: 0 };

fn started(sub: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    upsert_summary(&mut rows, &summary(sub, 3000));
    rows
}

fn ups(rows: &mut Vec<Row>, n: usize) {
    for _ in 0..n {
        apply_event(rows, "a", &up("fra05"));
    }
}

#[test]
fn provisioned_and_summary_in_either_order_make_one_row_with_the_real_port() {
    let mut a = Vec::new();
    apply_event(&mut a, "a", &provisioned("a"));
    upsert_summary(&mut a, &summary("a", 3000));
    let mut b = started("a");
    apply_event(&mut b, "a", &provisioned("a"));
    for rows in [a, b] {
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].local_port, 3000);
    }
}

#[test]
fn a_row_known_only_from_its_event_has_port_zero() {
    let mut rows = Vec::new();
    apply_event(&mut rows, "a", &provisioned("a"));
    assert_eq!(rows[0].local_port, 0);
    assert_eq!(rows[0].status, Status::Starting);
}

#[test]
fn one_to_three_connections_is_degraded_and_four_is_live() {
    let mut rows = started("a");
    for n in 1..=3 {
        ups(&mut rows, 1);
        assert_eq!(rows[0].status, Status::Degraded, "{n} up");
    }
    ups(&mut rows, 1);
    assert_eq!(rows[0].status, Status::Live);
}

#[test]
fn losing_one_of_four_is_degraded_and_giving_up_counts_as_a_loss() {
    let mut rows = started("a");
    ups(&mut rows, 4);
    apply_event(&mut rows, "a", &LOST);
    assert_eq!(
        (rows[0].connections_up, rows[0].status),
        (3, Status::Degraded)
    );
    apply_event(
        &mut rows,
        "a",
        &TunnelEvent::ConnectionGaveUp {
            index: 1,
            code: ErrorCode::EdgeRegistrationRefused,
        },
    );
    assert_eq!(rows[0].connections_up, 2);
}

#[test]
fn a_retry_is_not_a_second_loss() {
    let mut rows = started("a");
    ups(&mut rows, 4);
    apply_event(&mut rows, "a", &LOST);
    apply_event(
        &mut rows,
        "a",
        &TunnelEvent::ConnectionRetrying {
            index: 0,
            attempt: 1,
            delay: Duration::from_secs(1),
        },
    );
    assert_eq!(rows[0].connections_up, 3);
}

#[test]
fn connections_are_capped_at_four_and_never_go_below_zero() {
    let mut rows = started("a");
    ups(&mut rows, 6);
    assert_eq!(rows[0].connections_up, CONNECTIONS);
    let mut rows = started("a");
    apply_event(&mut rows, "a", &LOST);
    assert_eq!(
        (rows[0].connections_up, rows[0].status),
        (0, Status::Starting)
    );
}

#[test]
fn the_operators_message_rides_in_on_provisioned_and_follows_a_re_announce() {
    let mut rows = started("a");
    assert_eq!(rows[0].message, None);
    let with = |message: Option<&str>| TunnelEvent::Provisioned {
        url: "https://a.nport.link".into(),
        subdomain: "a".into(),
        expires_at: 1_000,
        limits: None,
        message: message.map(Into::into),
    };
    apply_event(&mut rows, "a", &with(Some("Chào anh em")));
    assert_eq!(rows[0].message.as_deref(), Some("Chào anh em"));
    // The node is the authority: a later announcement without one clears it.
    apply_event(&mut rows, "a", &with(None));
    assert_eq!(rows[0].message, None);
}

#[test]
fn colo_is_unknown_until_a_connection_and_the_first_one_wins() {
    let mut rows = started("a");
    assert_eq!(rows[0].colo, None);
    apply_event(&mut rows, "a", &up("hkg09"));
    apply_event(&mut rows, "a", &up("fra05"));
    assert_eq!(rows[0].colo.as_deref(), Some("hkg09"));
}

#[test]
fn stopping_is_sticky_through_losses() {
    let mut rows = started("a");
    ups(&mut rows, 4);
    apply_event(
        &mut rows,
        "a",
        &TunnelEvent::ShuttingDown {
            reason: ShutdownReason::Requested,
        },
    );
    for _ in 0..4 {
        apply_event(&mut rows, "a", &LOST);
    }
    assert_eq!(rows[0].status, Status::Stopping);
}

#[test]
fn stopped_removes_the_row_and_is_harmless_for_an_unknown_one() {
    let mut rows = started("a");
    apply_event(&mut rows, "a", &TunnelEvent::Stopped { drained: true });
    assert!(rows.is_empty());
    apply_event(&mut rows, "zz", &TunnelEvent::Stopped { drained: false });
    assert!(rows.is_empty());
}

#[test]
fn an_event_applies_only_to_its_subdomain_and_never_resurrects() {
    let mut rows = started("a");
    upsert_summary(&mut rows, &summary("b", 5173));
    apply_event(&mut rows, "b", &up("fra05"));
    assert_eq!((rows[0].connections_up, rows[1].connections_up), (0, 1));
    let before = rows.clone();
    apply_event(&mut rows, "ghost", &up("fra05"));
    assert_eq!(rows, before);
}

#[test]
fn live_count_excludes_starting_and_stopping() {
    let mut rows = started("a");
    assert_eq!(live_count(&rows), 0);
    ups(&mut rows, 1);
    assert_eq!(live_count(&rows), 1);
    ups(&mut rows, 3);
    assert_eq!(live_count(&rows), 1);
    apply_event(
        &mut rows,
        "a",
        &TunnelEvent::ShuttingDown {
            reason: ShutdownReason::LeaseExpired,
        },
    );
    assert_eq!(live_count(&rows), 0);
}

/// `TunnelEvent` is `#[non_exhaustive]`, so no match here can fail to compile when core grows a
/// variant; core's own `event.rs` test is that guard. This one walks every variant known today.
#[test]
fn every_event_variant_in_sequence_ends_with_no_rows() {
    let all = [
        provisioned("a"),
        up("fra05"),
        LOST,
        TunnelEvent::ConnectionRetrying {
            index: 0,
            attempt: 1,
            delay: Duration::ZERO,
        },
        TunnelEvent::ConnectionGaveUp {
            index: 0,
            code: ErrorCode::EdgeRegistrationRefused,
        },
        TunnelEvent::ShuttingDown {
            reason: ShutdownReason::ConnectionsExhausted,
        },
        TunnelEvent::Stopped { drained: true },
    ];
    let mut rows = Vec::new();
    for event in &all {
        apply_event(&mut rows, "a", event);
    }
    assert!(rows.is_empty());
}

#[test]
fn the_menu_bar_shows_no_dot_for_no_tunnels_and_the_worst_one_otherwise() {
    assert_eq!(overall(&[]), None);
    let mut rows = started("a");
    assert_eq!(overall(&rows), Some(Health::Partial), "starting");
    ups(&mut rows, 4);
    assert_eq!(overall(&rows), Some(Health::Serving));
    upsert_summary(&mut rows, &summary("b", 4000));
    assert_eq!(
        overall(&rows),
        Some(Health::Partial),
        "one serving, one starting"
    );
    for _ in 0..4 {
        apply_event(&mut rows, "b", &up("SIN"));
    }
    apply_event(&mut rows, "b", &LOST);
    assert_eq!(health(&rows[1]), Health::Partial, "three of four");
    for _ in 0..3 {
        apply_event(&mut rows, "b", &LOST);
    }
    assert_eq!(
        health(&rows[1]),
        Health::Down,
        "was up, lost every connection"
    );
    assert_eq!(overall(&rows), Some(Health::Down));
    assert_eq!(Health::Down.color(), accent::RED);
}
