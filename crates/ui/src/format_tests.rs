use jiff::tz::TimeZone;

use super::*;

#[test]
fn grouping_follows_each_language() {
    assert_eq!(group(1_204, Lang::En), "1,204");
    assert_eq!(group(1_204, Lang::Vi), "1.204");
    assert_eq!(group(1_204, Lang::Es), "1204");
    assert_eq!(group(12_345, Lang::Es), "12.345");
    assert_eq!(group(1_204_567, Lang::En), "1,204,567");
    assert_eq!(group(0, Lang::En), "0");
    assert_eq!(group(12, Lang::Vi), "12");
}

#[test]
fn bytes_switch_unit_at_1024() {
    assert_eq!(bytes(0), "0 B");
    assert_eq!(bytes(1023), "1023 B");
    assert_eq!(bytes(1024), "1.0 KB");
    assert_eq!(bytes(1_204), "1.2 KB");
    assert_eq!(bytes(1_048_576), "1.0 MB");
}

/// 2026-08-01T14:05:09Z.
const AUG_1: i64 = 1_785_593_109_000;

#[test]
fn dates_read_the_way_intl_wrote_them() {
    let utc = TimeZone::UTC;
    assert_eq!(short_date(AUG_1, Lang::En, &utc), "Aug 1");
    assert_eq!(short_date(AUG_1, Lang::Vi, &utc), "1 thg 8");
    assert_eq!(short_date(AUG_1, Lang::Es, &utc), "1 ago");
    assert_eq!(time(AUG_1, Lang::En, &utc), "2:05:09 PM");
    assert_eq!(time(AUG_1, Lang::Vi, &utc), "14:05:09");
    assert_eq!(date_time(AUG_1, Lang::En, &utc), "8/1/2026, 2:05:09 PM");
    assert_eq!(date_time(AUG_1, Lang::Vi, &utc), "14:05:09 1/8/2026");
    assert_eq!(date_time(AUG_1, Lang::Es, &utc), "1/8/2026, 14:05:09");
}

#[test]
fn midnight_is_local_not_utc() {
    let utc = TimeZone::UTC;
    assert_eq!(
        midnight_ms(AUG_1, &utc),
        AUG_1 - (14 * 3600 + 5 * 60 + 9) * 1000
    );
    let saigon = TimeZone::fixed(jiff::tz::offset(7));
    // 21:05 in Saigon on Aug 1; its midnight is 17:00Z on Jul 31.
    assert_eq!(
        midnight_ms(AUG_1, &saigon),
        AUG_1 - (21 * 3600 + 5 * 60 + 9) * 1000
    );
}

#[test]
fn twelve_o_clock_is_pm_and_midnight_is_am() {
    let utc = TimeZone::UTC;
    let noon = AUG_1 - (2 * 3600 + 5 * 60 + 9) * 1000;
    assert_eq!(time(noon, Lang::En, &utc), "12:00:00 PM");
    assert_eq!(time(noon - 12 * 3_600_000, Lang::En, &utc), "12:00:00 AM");
}
