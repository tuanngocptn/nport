use jiff::civil::date;
use jiff::tz::TimeZone;

use super::*;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 86_400_000;

/// A zone a few hours off UTC, so "local midnight" is not UTC midnight by accident.
fn tz() -> TimeZone {
    TimeZone::fixed(jiff::tz::offset(7))
}

fn local(y: i16, m: i8, d: i8, h: i8) -> i64 {
    date(y, m, d)
        .at(h, 0, 0, 0)
        .to_zoned_datetime(tz())
        .map(|z| z.timestamp().as_millisecond())
        .expect("a valid local time")
}

/// 2026-08-12, 14:00 local.
fn now() -> i64 {
    local(2026, 8, 12, 14)
}

#[test]
fn says_a_running_tunnel_is_running_whatever_its_date() {
    assert_eq!(
        when_label(now() - 40 * DAY, now(), true, Lang::En, &tz()),
        "Running now"
    );
}

#[test]
fn says_today_for_something_run_this_morning() {
    assert_eq!(
        when_label(now() - 6 * HOUR, now(), false, Lang::En, &tz()),
        "Today"
    );
    assert_eq!(
        when_label(local(2026, 8, 12, 0), now(), false, Lang::En, &tz()),
        "Today",
        "local midnight itself is today"
    );
}

#[test]
fn says_yesterday_for_the_calendar_day_before() {
    assert_eq!(
        when_label(now() - 20 * HOUR, now(), false, Lang::En, &tz()),
        "Yesterday"
    );
    assert_eq!(
        when_label(local(2026, 8, 11, 0), now(), false, Lang::En, &tz()),
        "Yesterday"
    );
}

#[test]
fn counts_calendar_days_so_last_night_is_yesterday_rather_than_today() {
    assert_eq!(
        when_label(local(2026, 8, 11, 23), now(), false, Lang::En, &tz()),
        "Yesterday"
    );
}

#[test]
fn falls_back_to_a_bare_date_further_back() {
    assert_eq!(
        when_label(local(2026, 8, 10, 23), now(), false, Lang::En, &tz()),
        "Aug 10"
    );
    let label = when_label(local(2026, 8, 1, 9), now(), false, Lang::En, &tz());
    assert_eq!(label, "Aug 1");
    assert!(!label.contains("2026"));
}

#[test]
fn formats_the_bare_date_in_the_language_it_is_given() {
    let august1 = local(2026, 8, 1, 9);
    assert_eq!(
        when_label(august1, now(), false, Lang::Vi, &tz()),
        "1 thg 8"
    );
    assert_eq!(when_label(august1, now(), false, Lang::Es, &tz()), "1 ago");
    assert_eq!(when_label(now(), now(), false, Lang::Vi, &tz()), "Hôm nay");
}

#[test]
fn requests_speak_the_language_they_are_given() {
    assert_eq!(requests_label(Some(12), Lang::Vi), "12 request");
    assert_eq!(requests_label(Some(12), Lang::Es), "12 reqs");
}

#[test]
fn requests_group_thousands_in_the_app_language() {
    assert_eq!(requests_label(Some(1204), Lang::En), "1,204 reqs");
    assert_eq!(requests_label(Some(1204), Lang::Vi), "1.204 request");
    assert_eq!(requests_label(Some(1204), Lang::Es), "1204 reqs");
}

#[test]
fn requests_keep_a_genuine_zero() {
    assert_eq!(requests_label(Some(0), Lang::En), "0 reqs");
}

#[test]
fn requests_draw_a_dash_when_the_count_is_not_known() {
    assert_eq!(requests_label(None, Lang::En), "—");
}
