//! Numbers, dates and sizes in the **app** language, not the OS's (spec §5). The old app used
//! `Intl`; these are hand tables reproducing its output for en/vi/es (D10, spec §9 item 18).

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::i18n::Lang;

/// `n` grouped as `Intl.NumberFormat` does: en `1,204`, vi `1.204`, es `1204` but `12.345` —
/// Spanish does not group four digits.
pub fn group(n: u64, lang: Lang) -> String {
    let digits = n.to_string();
    let (sep, min) = match lang {
        Lang::En => (',', 4),
        Lang::Vi | Lang::Vibe => ('.', 4),
        Lang::Es => ('.', 5),
    };
    if digits.len() < min {
        return digits;
    }
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// `formatBytes`: `<1024` → `n B`; `<1 MiB` → `x.y KB`; else `x.y MB`.
pub fn bytes(n: u64) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1_048_576 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{:.1} MB", n as f64 / 1_048_576.0)
    }
}

/// Epoch ms of the local midnight that starts the day holding `now_ms`, in `tz`.
pub fn midnight_ms(now_ms: i64, tz: &TimeZone) -> i64 {
    let Ok(at) = Timestamp::from_millisecond(now_ms) else {
        return now_ms;
    };
    at.to_zoned_datetime(tz.clone())
        .start_of_day()
        .map_or(now_ms, |z| z.timestamp().as_millisecond())
}

/// The OS zone, or UTC when it cannot be read.
pub fn local_zone() -> TimeZone {
    TimeZone::try_system().unwrap_or(TimeZone::UTC)
}

const MONTHS_EN: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const MONTHS_ES: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
];

/// Month and day, no year: en `Aug 1`, vi `1 thg 8`, es `1 ago`.
pub fn short_date(at_ms: i64, lang: Lang, tz: &TimeZone) -> String {
    let Ok(at) = Timestamp::from_millisecond(at_ms) else {
        return "—".to_owned();
    };
    let date = at.to_zoned_datetime(tz.clone()).date();
    let (month, day) = (date.month() as usize, date.day());
    let m = month.clamp(1, 12) - 1;
    match lang {
        Lang::En => format!("{} {day}", MONTHS_EN[m]),
        Lang::Vi | Lang::Vibe => format!("{day} thg {month}"),
        Lang::Es => format!("{day} {}", MONTHS_ES[m]),
    }
}

/// Time of day with seconds: en `2:05:09 PM`, vi and es `14:05:09`.
pub fn time(at_ms: i64, lang: Lang, tz: &TimeZone) -> String {
    let Ok(at) = Timestamp::from_millisecond(at_ms) else {
        return "—".to_owned();
    };
    let t = at.to_zoned_datetime(tz.clone()).time();
    let (h, m, s) = (t.hour(), t.minute(), t.second());
    match lang {
        Lang::En => {
            let (h12, half) = match h {
                0 => (12, "AM"),
                1..=11 => (h, "AM"),
                12 => (12, "PM"),
                _ => (h - 12, "PM"),
            };
            format!("{h12}:{m:02}:{s:02} {half}")
        }
        Lang::Vi | Lang::Vibe | Lang::Es => format!("{h:02}:{m:02}:{s:02}"),
    }
}

/// Date and time: en `8/1/2026, 2:05:09 PM`, vi `14:05:09 1/8/2026`, es `1/8/2026, 14:05:09`.
pub fn date_time(at_ms: i64, lang: Lang, tz: &TimeZone) -> String {
    let Ok(at) = Timestamp::from_millisecond(at_ms) else {
        return "—".to_owned();
    };
    let d = at.to_zoned_datetime(tz.clone()).date();
    let clock = time(at_ms, lang, tz);
    match lang {
        Lang::En => format!("{}/{}/{}, {clock}", d.month(), d.day(), d.year()),
        Lang::Vi | Lang::Vibe => format!("{clock} {}/{}/{}", d.day(), d.month(), d.year()),
        Lang::Es => format!("{}/{}/{}, {clock}", d.day(), d.month(), d.year()),
    }
}

/// Now, in epoch ms.
pub fn now_ms() -> i64 {
    Timestamp::now().as_millisecond()
}

#[cfg(test)]
#[path = "format_tests.rs"]
mod tests;
