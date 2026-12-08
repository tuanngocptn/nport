//! Tunnel rows (spec §3.1, the old `nport/main:apps/desktop/src/lib/tunnel-state.ts`): the shell's list, driven by command results
//! and `TunnelEvent`s, which race — so every step is idempotent.

use egui::Color32;

use crate::backend::{TunnelEvent, TunnelSummary};
use crate::theme::accent;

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
    pub local_host: Option<String>,
    pub connections_up: u8,
    pub status: Status,
    pub colo: Option<String>,
    /// The line the node's operator left for its users (ADR-0114), from `Provisioned`.
    pub message: Option<String>,
}

/// A command result. Absent → appended as starting; present → only url, expiry and port change.
pub fn upsert_summary(rows: &mut Vec<Row>, summary: &TunnelSummary) {
    match rows.iter_mut().find(|r| r.subdomain == summary.subdomain) {
        Some(row) => {
            row.url.clone_from(&summary.url);
            row.expires_at = summary.expires_at;
            row.local_port = summary.local_port;
            row.local_host.clone_from(&summary.local_host);
        }
        None => rows.push(Row {
            subdomain: summary.subdomain.clone(),
            url: summary.url.clone(),
            expires_at: summary.expires_at,
            local_port: summary.local_port,
            local_host: summary.local_host.clone(),
            connections_up: 0,
            status: Status::Starting,
            colo: None,
            message: None,
        }),
    }
}

/// One event for `subdomain`. An event for a row that does not exist never resurrects it.
pub fn apply_event(rows: &mut Vec<Row>, subdomain: &str, event: &TunnelEvent) {
    if let TunnelEvent::Provisioned {
        url,
        subdomain: sub,
        expires_at,
        message,
        ..
    } = event
    {
        // The command result carries the real target and may arrive second; 0 until then.
        let (local_port, local_host) = rows
            .iter()
            .find(|r| r.subdomain == *sub)
            .map_or((0, None), |r| (r.local_port, r.local_host.clone()));
        upsert_summary(
            rows,
            &TunnelSummary {
                url: url.clone(),
                subdomain: sub.clone(),
                expires_at: *expires_at,
                local_port,
                local_host,
            },
        );
        if let Some(row) = rows.iter_mut().find(|r| r.subdomain == *sub) {
            row.message.clone_from(message);
        }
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

/// How a tunnel is doing, as the menu bar's dots show it. Ordered, so the worst one wins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Health {
    /// Every connection up.
    Serving,
    /// Coming up, going down, or short of connections.
    Partial,
    /// It was up and has lost every connection.
    Down,
}

impl Health {
    pub const fn color(self) -> Color32 {
        match self {
            Health::Serving => accent::GREEN,
            Health::Partial => accent::YELLOW,
            Health::Down => accent::RED,
        }
    }
}

pub fn health(row: &Row) -> Health {
    match row.status {
        Status::Live => Health::Serving,
        // A colo is only ever set by a connection coming up, so zero now means all were lost.
        Status::Starting if row.colo.is_some() => Health::Down,
        _ => Health::Partial,
    }
}

/// The worst tunnel's health; `None` when nothing runs, which the icon shows as no dot at all.
pub fn overall(rows: &[Row]) -> Option<Health> {
    rows.iter().map(health).max()
}

#[cfg(test)]
#[path = "tunnels_tests.rs"]
mod tests;
