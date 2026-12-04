//! The GitHub star count (spec §2.4, ADR-0062): one anonymous GET, cached in the data dir for six
//! hours, never a 0 standing in for unknown.

use std::path::Path;

/// The repository the star pills link to; its API twin answers with `stargazers_count`.
pub const REPO_API: &str = "https://api.github.com/repos/tuanngocptn/nport";

/// How long a count is shown without asking again. The old app's `nport-stars` TTL.
pub const TTL_MS: i64 = 6 * 60 * 60 * 1000;

/// The cache file's shape: the old app's `{count, at}`, moved from localStorage to a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Cached {
    pub count: u64,
    pub at: i64,
}

impl Cached {
    /// Fresh is younger than the TTL. A count from the future (a clock set back) counts as fresh,
    /// as the old app's `now − at < 6h` did.
    pub fn fresh(&self, now: i64) -> bool {
        now - self.at < TTL_MS
    }
}

/// The part of GitHub's answer that matters. `u64` refuses `null`, negatives and fractions — the
/// old `starsFromResponse` rule, enforced by the type.
#[derive(Debug, serde::Deserialize)]
pub struct Repo {
    pub stargazers_count: u64,
}

/// The cached count, or `None` when there is none or it does not parse.
pub fn read(path: &Path) -> Option<Cached> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// Best effort: a cache that cannot be written only costs a refetch next launch.
pub fn write(path: &Path, cached: Cached) {
    if let Ok(text) = serde_json::to_string(&cached) {
        let _ = std::fs::write(path, text);
    }
}

#[cfg(test)]
#[path = "stars_tests.rs"]
mod tests;
