use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::tz::{Offset, TimeZone};

use super::*;
use crate::state::tunnels::Status;

fn at(ms: i64) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(ms as u64)
}

fn ms(list: &[u64]) -> Vec<Duration> {
    list.iter().map(|m| Duration::from_millis(*m)).collect()
}

fn row(sub: &str, colo: Option<&str>) -> Row {
    Row {
        subdomain: sub.into(),
        url: format!("https://{sub}.nport.link"),
        expires_at: 0,
        local_port: 3000,
        local_host: None,
        connections_up: 0,
        status: Status::Starting,
        colo: colo.map(Into::into),
        message: None,
    }
}

// 2026-08-01T12:00:00Z.
const NOON_UTC: i64 = 1_785_585_600_000;
const HOUR: i64 = 3_600_000;

#[test]
fn requests_today_counts_from_local_midnight() {
    let utc = TimeZone::UTC;
    let midnight = NOON_UTC - 12 * HOUR;
    let ats = [at(midnight - 1), at(midnight), at(NOON_UTC - 1)];
    assert_eq!(requests_today(ats, NOON_UTC, &utc), 2);
}

#[test]
fn requests_today_uses_the_zone_not_utc() {
    // At 12:00Z it is already 02:00 the next day in UTC+14, so midnight there is 10:00Z.
    let kiribati = TimeZone::fixed(Offset::constant(14));
    let ats = [at(NOON_UTC - 3 * HOUR), at(NOON_UTC - HOUR)];
    assert_eq!(requests_today(ats, NOON_UTC, &kiribati), 1);
    assert_eq!(requests_today(ats, NOON_UTC, &TimeZone::UTC), 2);
}

#[test]
fn requests_today_is_zero_with_no_exchanges() {
    assert_eq!(requests_today([], NOON_UTC, &TimeZone::UTC), 0);
}

#[test]
fn median_of_an_odd_count_is_the_middle() {
    assert_eq!(median_latency(ms(&[50, 10, 30])), Some(30));
}

#[test]
fn median_of_an_even_count_rounds_the_middle_pair() {
    assert_eq!(median_latency(ms(&[40, 10, 30, 20])), Some(25));
    assert_eq!(median_latency(ms(&[10, 21])), Some(16));
}

#[test]
fn median_of_nothing_is_unknown() {
    assert_eq!(median_latency([]), None);
}

#[test]
fn edge_regions_are_distinct_known_colos_in_row_order() {
    let rows = [
        row("a", Some("hkg09")),
        row("b", None),
        row("c", Some("fra05")),
        row("d", Some("hkg09")),
    ];
    assert_eq!(edge_regions(&rows).as_deref(), Some("hkg09 · fra05"));
}

#[test]
fn edge_regions_are_unknown_until_a_connection_lands() {
    assert_eq!(edge_regions(&[row("a", None)]), None);
    assert_eq!(edge_regions(&[]), None);
}

#[test]
fn time_left_shows_hours_and_minutes_then_minutes_then_expired() {
    let now = 1_000_000;
    assert_eq!(
        time_left(now + 3 * HOUR + 12 * 60_000 + 59_999, now).as_deref(),
        Some("3h 12m")
    );
    assert_eq!(time_left(now + HOUR, now).as_deref(), Some("1h 0m"));
    assert_eq!(
        time_left(now + 59 * 60_000 + 1, now).as_deref(),
        Some("59m")
    );
    assert_eq!(time_left(now + 59_999, now).as_deref(), Some("0m"));
    assert_eq!(time_left(now, now), None);
    assert_eq!(time_left(now - 1, now), None);
}

#[test]
fn lease_fraction_is_clamped_and_unknown_without_a_duration() {
    let d = Some(4 * HOUR as u64);
    assert_eq!(lease_fraction(2 * HOUR, 0, d), Some(0.5));
    assert_eq!(lease_fraction(8 * HOUR, 0, d), Some(1.0));
    assert_eq!(lease_fraction(-HOUR, 0, d), Some(0.0));
    assert_eq!(lease_fraction(HOUR, 0, None), None);
    assert_eq!(lease_fraction(HOUR, 0, Some(0)), None);
    assert_eq!(lease_fraction(0, HOUR, Some(0)), None);
}

#[test]
fn free_slots_never_go_negative_and_unknown_stays_unknown() {
    assert_eq!(free_slots(Some(3), 0), Some(3));
    assert_eq!(free_slots(Some(3), 2), Some(1));
    assert_eq!(free_slots(Some(3), 5), Some(0));
    assert_eq!(free_slots(None, 1), None);
}

#[test]
fn the_slot_shows_when_unknown_or_free() {
    assert!(shows_slot(None));
    assert!(shows_slot(Some(1)));
    assert!(!shows_slot(Some(0)));
}
