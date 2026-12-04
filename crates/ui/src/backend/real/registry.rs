//! The running tunnels, keyed by the subdomain actually claimed (spec §4.3).
//!
//! A `std::sync::Mutex`: nothing here is held across an `.await`. Stopping takes the tunnel out
//! first and drains it after the lock is gone, which is why `remove` returns the value.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use nport_core::tunnel::Tunnel;

use crate::backend::TunnelSummary;

/// What the registry needs from what it stores; a trait so the bookkeeping is testable without
/// provisioning a real [`Tunnel`].
pub trait Described {
    fn url(&self) -> &str;
    fn subdomain(&self) -> &str;
    fn expires_at(&self) -> i64;
}

impl Described for Tunnel {
    fn url(&self) -> &str {
        Tunnel::url(self)
    }
    fn subdomain(&self) -> &str {
        Tunnel::subdomain(self)
    }
    fn expires_at(&self) -> i64 {
        Tunnel::expires_at(self)
    }
}

/// Distinguishes one tunnel from the next one with the same name, so a dead tunnel's pump cannot
/// evict the live successor.
pub type TunnelId = u64;

#[derive(Debug)]
struct Entry<T> {
    inner: T,
    local_port: u16,
    local_host: Option<String>,
    id: TunnelId,
}

#[derive(Debug)]
pub struct Registry<T> {
    running: Mutex<HashMap<String, Entry<T>>>,
    next_id: AtomicU64,
}

impl<T: Described> Default for Registry<T> {
    fn default() -> Self {
        Registry {
            running: Mutex::new(HashMap::new()),
            next_id: AtomicU64::new(1),
        }
    }
}

impl<T: Described> Registry<T> {
    fn running(&self) -> MutexGuard<'_, HashMap<String, Entry<T>>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds a tunnel; returns its summary, a fresh id, and whatever it displaced (the caller drains
    /// that — dropping it would leak a live lease).
    pub fn insert(
        &self,
        tunnel: T,
        local_port: u16,
        local_host: Option<String>,
    ) -> (TunnelSummary, TunnelId, Option<T>) {
        let summary = summarize(&tunnel, local_port, local_host.clone());
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let displaced = self
            .running()
            .insert(
                tunnel.subdomain().to_owned(),
                Entry {
                    inner: tunnel,
                    local_port,
                    local_host,
                    id,
                },
            )
            .map(|entry| entry.inner);
        (summary, id, displaced)
    }

    /// Removes `subdomain` only if it is still the tunnel with `id`.
    pub fn remove_if(&self, subdomain: &str, id: TunnelId) -> Option<T> {
        let mut running = self.running();
        match running.get(subdomain) {
            Some(entry) if entry.id == id => running.remove(subdomain).map(|entry| entry.inner),
            _ => None,
        }
    }

    pub fn remove(&self, subdomain: &str) -> Option<T> {
        self.running().remove(subdomain).map(|entry| entry.inner)
    }

    /// Every running tunnel, sorted by subdomain so rows do not jump between refetches.
    pub fn list(&self) -> Vec<TunnelSummary> {
        let mut summaries: Vec<TunnelSummary> = self
            .running()
            .values()
            .map(|entry| summarize(&entry.inner, entry.local_port, entry.local_host.clone()))
            .collect();
        summaries.sort_by(|a, b| a.subdomain.cmp(&b.subdomain));
        summaries
    }

    pub fn drain(&self) -> Vec<T> {
        self.running()
            .drain()
            .map(|(_, entry)| entry.inner)
            .collect()
    }
}

fn summarize<T: Described>(
    tunnel: &T,
    local_port: u16,
    local_host: Option<String>,
) -> TunnelSummary {
    TunnelSummary {
        url: tunnel.url().to_owned(),
        subdomain: tunnel.subdomain().to_owned(),
        expires_at: tunnel.expires_at(),
        local_port,
        local_host,
    }
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
