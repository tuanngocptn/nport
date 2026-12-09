//! The Nodes screen's rules (spec §3.5, the old `nport/main:apps/desktop/src/lib/nodes-state.ts`).

use crate::backend::{NetworkCapacity, Node, NodeListResponse, NodeStatus};
use crate::i18n::Key;

/// What the node list shows, also exposed as `directory-state:<id>` for tests (spec §6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryState {
    Loading,
    /// The call failed — distinct from answering with nothing (defect 208).
    Unreachable,
    Empty,
    Listed,
}

impl DirectoryState {
    pub const fn id(self) -> &'static str {
        match self {
            DirectoryState::Loading => "loading",
            DirectoryState::Unreachable => "unreachable",
            DirectoryState::Empty => "empty",
            DirectoryState::Listed => "listed",
        }
    }

    /// The panel's sentence, or `None` when there are rows to draw.
    pub const fn message(self) -> Option<Key> {
        match self {
            DirectoryState::Loading => Some(Key::NodesLoading),
            DirectoryState::Unreachable => Some(Key::NodesUnreachable),
            DirectoryState::Empty => Some(Key::NodesNone),
            DirectoryState::Listed => None,
        }
    }
}

/// Unreachable is checked first: a failed refresh after a success still reports unreachable.
pub fn directory_state(directory: Option<&NodeListResponse>, unreachable: bool) -> DirectoryState {
    match directory {
        _ if unreachable => DirectoryState::Unreachable,
        None => DirectoryState::Loading,
        Some(d) if d.nodes.is_empty() => DirectoryState::Empty,
        Some(_) => DirectoryState::Listed,
    }
}

/// The network's free slots, never below zero; `None` (drawn `—`) when the network is unknown.
pub fn slots_available(network: Option<&NetworkCapacity>) -> Option<u64> {
    network.map(|n| n.max_active_tunnels.saturating_sub(n.active_tunnels))
}

/// A node row's button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeAction {
    /// Disabled: a preference the anchor cannot honour silently does nothing.
    Offline,
    /// Click un-prefers.
    Preferred,
    Prefer,
}

impl NodeAction {
    pub const fn key(self) -> Key {
        match self {
            NodeAction::Offline => Key::NodeOffline,
            NodeAction::Preferred => Key::UnpreferNode,
            NodeAction::Prefer => Key::PreferNode,
        }
    }
}

pub fn node_action(status: NodeStatus, preferred: bool) -> NodeAction {
    match status {
        NodeStatus::Down => NodeAction::Offline,
        _ if preferred => NodeAction::Preferred,
        _ => NodeAction::Prefer,
    }
}

/// Too full to be the default pick: 80% or more of its slots in use. Unknown capacity is not busy.
pub fn busy(node: &Node) -> bool {
    match (node.active_tunnels, node.max_active_tunnels) {
        (Some(used), Some(cap)) => used.saturating_mul(5) >= cap.saturating_mul(4),
        _ => false,
    }
}

/// A search box's filter: every word, ignoring case, appears in one of the fields. Blank matches all.
pub fn matches_query(query: &str, fields: &[&str]) -> bool {
    let fields: Vec<String> = fields.iter().map(|f| f.to_lowercase()).collect();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|word| fields.iter().any(|f| f.contains(word)))
}

#[cfg(test)]
#[path = "nodes_tests.rs"]
mod tests;
