//! The Tunnels screen's numbers (spec §3.1): the three stats, a card's time left and lease bar, and
//! the free slots. Every unknown is `None`, which the screen draws as `—`, never 0.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::tz::TimeZone;

use super::tunnels::Row;
use crate::format::midnight_ms;

/// Exchanges that arrived since the local midnight starting the day holding `now_ms`.
pub fn requests_today(
    ats: impl IntoIterator<Item = SystemTime>,
    now_ms: i64,
    tz: &TimeZone,
) -> usize {
    let midnight = midnight_ms(now_ms, tz);
    ats.into_iter()
        .filter(|at| epoch_ms(*at) >= midnight)
        .count()
}

fn epoch_ms(at: SystemTime) -> i64 {
    at.duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// The median duration in ms; an even count rounds the mean of the middle pair. `None` when empty.
pub fn median_latency(durations: impl IntoIterator<Item = Duration>) -> Option<u64> {
    let mut ms: Vec<u128> = durations.into_iter().map(|d| d.as_millis()).collect();
    ms.sort_unstable();
    let mid = ms.len() / 2;
    let median = match ms.len() {
        0 => return None,
        n if n % 2 == 1 => *ms.get(mid)?,
        _ => (ms.get(mid - 1)? + ms.get(mid)?).div_ceil(2),
    };
    Some(u64::try_from(median).unwrap_or(u64::MAX))
}

/// Distinct known colos in row order, joined ` · `; `None` when no row has one yet.
pub fn edge_regions(rows: &[Row]) -> Option<String> {
    let mut seen: Vec<&str> = Vec::new();
    for colo in rows.iter().filter_map(|r| r.colo.as_deref()) {
        if !seen.contains(&colo) {
            seen.push(colo);
        }
    }
    (!seen.is_empty()).then(|| seen.join(" · "))
}

/// `"{h}h {m}m"` or `"{m}m"`; `None` once the lease has run out (shown as `expired`).
pub fn time_left(expires_at: i64, now: i64) -> Option<String> {
    let remaining = expires_at.saturating_sub(now);
    if remaining <= 0 {
        return None;
    }
    let minutes = remaining / 60_000;
    let hours = minutes / 60;
    Some(if hours > 0 {
        format!("{hours}h {}m", minutes % 60)
    } else {
        format!("{minutes}m")
    })
}

/// How much of the lease is left, 0–1. `None` (no bar drawn) when the duration is unknown or ≤ 0.
pub fn lease_fraction(expires_at: i64, now: i64, duration_ms: Option<u64>) -> Option<f32> {
    let duration = duration_ms.filter(|d| *d > 0)?;
    let remaining = expires_at.saturating_sub(now) as f64;
    Some((remaining / duration as f64).clamp(0.0, 1.0) as f32)
}

/// Slots this machine has left; `None` when the server's limit is unknown.
pub fn free_slots(max_concurrent: Option<u64>, rows: usize) -> Option<u64> {
    max_concurrent.map(|max| max.saturating_sub(rows as u64))
}

/// The dashed slot shows while a slot may be free: unknown, or at least one.
pub fn shows_slot(free: Option<u64>) -> bool {
    free.is_none_or(|f| f > 0)
}

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
