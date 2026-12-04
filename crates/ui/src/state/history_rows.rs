//! History row labels (spec §3.4, the old `nport/main:apps/desktop/src/lib/history-state.ts`): when a session ran and how many
//! requests it carried, both in the **app** language.

use jiff::tz::TimeZone;

use crate::format;
use crate::i18n::{self, Key, Lang};

/// `Running now` while the subdomain is live; else Today / Yesterday by **calendar** day in `tz` (23:00
/// last night is Yesterday at 14:00), else the short date with no year.
pub fn when_label(at: i64, now: i64, running: bool, lang: Lang, tz: &TimeZone) -> String {
    const DAY_MS: i64 = 24 * 60 * 60 * 1000;
    if running {
        return i18n::t(lang, Key::RunningNow);
    }
    let midnight = format::midnight_ms(now, tz);
    if at >= midnight {
        i18n::t(lang, Key::Today)
    } else if at >= midnight - DAY_MS {
        i18n::t(lang, Key::Yesterday)
    } else {
        format::short_date(at, lang, tz)
    }
}

/// `1,204 reqs`, grouped in the app language; `—` when the count was never recorded (rule 12).
pub fn requests_label(n: Option<u64>, lang: Lang) -> String {
    match n {
        Some(n) => i18n::text(lang, Key::Reqs, &[("n", format::group(n, lang))]),
        None => "—".to_owned(),
    }
}

#[cfg(test)]
#[path = "history_rows_tests.rs"]
mod tests;
