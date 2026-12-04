//! The tunnels this app has run, for the History screen (spec §4.4).
//!
//! `<data dir>/history.json`, one row per subdomain, newest first, capped. Every operation is
//! best-effort and silent: a tunnel that serves perfectly while a JSON file fails to write has not
//! failed.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::Session;

/// How many sessions are kept.
pub const KEEP: usize = 50;

/// Moves `session` to the front, replacing any row for the same subdomain, and caps the list.
#[must_use]
pub fn upsert(mut sessions: Vec<Session>, session: Session) -> Vec<Session> {
    sessions.retain(|held| held.subdomain != session.subdomain);
    sessions.insert(0, session);
    sessions.truncate(KEEP);
    sessions
}

/// Records a count on the matching row. A row already pushed off the end is not resurrected.
pub fn set_requests(sessions: &mut [Session], subdomain: &str, requests: u64) {
    if let Some(session) = sessions.iter_mut().find(|s| s.subdomain == subdomain) {
        session.requests = Some(requests);
    }
}

/// Reads the file. Missing, unreadable or malformed is an empty history, never an error.
#[must_use]
pub fn load(path: &Path) -> Vec<Session> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Writes the file, best-effort.
pub fn save(path: &Path, sessions: &[Session]) {
    if let Ok(text) = serde_json::to_string_pretty(sessions) {
        let _ = std::fs::write(path, text);
    }
}

/// Live request counters, one per running tunnel, read once when the tunnel ends.
#[derive(Debug, Default)]
pub struct Counters(Mutex<HashMap<String, Arc<AtomicU64>>>);

impl Counters {
    /// Starts counting for `subdomain`, replacing any stale counter under the same name.
    pub fn insert(&self, subdomain: String, counter: Arc<AtomicU64>) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(subdomain, counter);
    }

    /// Stops counting and reports the total. `None` if nothing was counting, so a second stop of
    /// the same tunnel cannot report again.
    pub fn take(&self, subdomain: &str) -> Option<u64> {
        let counter = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(subdomain)?;
        Some(counter.load(Ordering::Relaxed))
    }
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
