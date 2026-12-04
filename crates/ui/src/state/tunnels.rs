//! Tunnel rows (spec §3.1, the old `nport/main:apps/desktop/src/lib/tunnel-state.ts`): the shell's list, driven by command results
//! and `TunnelEvent`s, which race — so every step is idempotent.

use crate::backend::{TunnelEvent, TunnelSummary};

/// Connections a tunnel holds when healthy.
pub const CONNECTIONS: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Starting,
    Live,
    Degraded,
    Stopping,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub subdomain: String,
    pub url: String,
    pub expires_at: i64,
    pub local_port: u16,
    pub connections_up: u8,
    pub status: Status,
    pub colo: Option<String>,
}

/// A command result. Absent → appended as starting; present → only url, expiry and port change.
pub fn upsert_summary(rows: &mut Vec<Row>, summary: &TunnelSummary) {
    match rows.iter_mut().find(|r| r.subdomain == summary.subdomain) {
        Some(row) => {
            row.url.clone_from(&summary.url);
            row.expires_at = summary.expires_at;
            row.local_port = summary.local_port;
        }
        None => rows.push(Row {
            subdomain: summary.subdomain.clone(),
            url: summary.url.clone(),
            expires_at: summary.expires_at,
            local_port: summary.local_port,
            connections_up: 0,
            status: Status::Starting,
            colo: None,
        }),
    }
}

/// One event for `subdomain`. An event for a row that does not exist never resurrects it.
pub fn apply_event(rows: &mut Vec<Row>, subdomain: &str, event: &TunnelEvent) {
    if let TunnelEvent::Provisioned {
        url,
        subdomain: sub,
        expires_at,
    } = event
    {
        // The command result carries the real port and may arrive second; 0 until then.
        let local_port = rows
            .iter()
            .find(|r| r.subdomain == *sub)
            .map_or(0, |r| r.local_port);
        upsert_summary(
            rows,
            &TunnelSummary {
                url: url.clone(),
                subdomain: sub.clone(),
                expires_at: *expires_at,
                local_port,
            },
        );
        return;
    }
    if matches!(event, TunnelEvent::Stopped { .. }) {
        rows.retain(|r| r.subdomain != subdomain);
        return;
    }
    let Some(row) = rows.iter_mut().find(|r| r.subdomain == subdomain) else {
        return;
    };
    match event {
        TunnelEvent::ConnectionUp { colo, .. } => {
            row.connections_up = (row.connections_up + 1).min(CONNECTIONS);
            // The first colo wins: a reconnect to another colo does not relabel the tunnel.
            if row.colo.is_none() {
                row.colo = Some(colo.clone());
            }
        }
        TunnelEvent::ConnectionLost { .. } | TunnelEvent::ConnectionGaveUp { .. } => {
            row.connections_up = row.connections_up.saturating_sub(1);
        }
        TunnelEvent::ShuttingDown { .. } => row.status = Status::Stopping,
        // A retry is not a second loss; unknown future variants change nothing.
        _ => return,
    }
    row.status = status_of(row);
}

fn status_of(row: &Row) -> Status {
    match (row.status, row.connections_up) {
        (Status::Stopping, _) => Status::Stopping,
        (_, 0) => Status::Starting,
        (_, CONNECTIONS) => Status::Live,
        _ => Status::Degraded,
    }
}

/// Rows serving traffic: live or degraded.
pub fn live_count(rows: &[Row]) -> usize {
    rows.iter()
        .filter(|r| matches!(r.status, Status::Live | Status::Degraded))
        .count()
}

#[cfg(test)]
#[path = "tunnels_tests.rs"]
mod tests;
