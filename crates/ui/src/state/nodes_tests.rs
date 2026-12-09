use super::*;
use crate::backend::Node;

fn directory(n: usize) -> NodeListResponse {
    NodeListResponse {
        network: None,
        nodes: (0..n)
            .map(|i| Node {
                active_tunnels: None,
                domain: "nport.link".into(),
                id: format!("n{i}"),
                last_seen_at: 0,
                max_active_tunnels: None,
                max_concurrent_per_source: None,
                max_creates_per_hour_per_source: None,
                abuse_contact: None,
                message: None,
                status: NodeStatus::Up,
                tunnel_duration_ms: None,
                url: "https://gw.nport.link".into(),
                version: "3.0.0".into(),
            })
            .collect(),
        refresh_after_ms: 0,
    }
}

#[test]
fn reports_unreachable_not_empty_when_the_call_failed_and_left_an_empty_directory() {
    assert_eq!(
        directory_state(Some(&directory(0)), true),
        DirectoryState::Unreachable
    );
}

#[test]
fn reports_empty_when_the_registry_answered_with_nothing_listed() {
    assert_eq!(
        directory_state(Some(&directory(0)), false),
        DirectoryState::Empty
    );
}

#[test]
fn reports_loading_only_before_the_first_answer() {
    assert_eq!(directory_state(None, false), DirectoryState::Loading);
}

#[test]
fn reports_unreachable_even_when_a_previous_answer_left_nodes_in_hand() {
    assert_eq!(
        directory_state(Some(&directory(2)), true),
        DirectoryState::Unreachable
    );
}

#[test]
fn reports_the_list_when_there_is_one() {
    assert_eq!(
        directory_state(Some(&directory(2)), false),
        DirectoryState::Listed
    );
}

#[test]
fn gives_each_empty_state_its_own_sentence_and_a_list_none() {
    let loading = DirectoryState::Loading.message();
    let unreachable = DirectoryState::Unreachable.message();
    let empty = DirectoryState::Empty.message();
    assert!(loading.is_some() && unreachable.is_some() && empty.is_some());
    assert_ne!(loading, unreachable);
    assert_ne!(loading, empty);
    assert_ne!(unreachable, empty);
    assert_eq!(DirectoryState::Listed.message(), None);
}

#[test]
fn slots_available_is_the_headroom_never_negative_and_unknown_is_none() {
    let cap = |active, max| NetworkCapacity {
        active_tunnels: active,
        max_active_tunnels: max,
        nodes_online: 2,
    };
    assert_eq!(slots_available(Some(&cap(47, 380))), Some(333));
    assert_eq!(slots_available(Some(&cap(400, 380))), Some(0));
    assert_eq!(slots_available(None), None);
}

#[test]
fn a_down_node_is_offline_even_when_preferred() {
    assert_eq!(node_action(NodeStatus::Down, true), NodeAction::Offline);
    assert_eq!(node_action(NodeStatus::Down, false), NodeAction::Offline);
}

#[test]
fn a_reachable_node_offers_prefer_or_shows_preferred() {
    assert_eq!(node_action(NodeStatus::Up, false), NodeAction::Prefer);
    assert_eq!(node_action(NodeStatus::Degraded, false), NodeAction::Prefer);
    assert_eq!(node_action(NodeStatus::Up, true), NodeAction::Preferred);
    assert_eq!(NodeAction::Preferred.key(), Key::UnpreferNode);
}

#[test]
fn a_search_matches_every_word_in_any_field_ignoring_case() {
    let fields = ["heyboss.wtf", "https://gw.heyboss.wtf"];
    assert!(matches_query("", &fields));
    assert!(matches_query("  ", &fields));
    assert!(matches_query("HeyBoss", &fields));
    assert!(matches_query("gw wtf", &fields));
    assert!(!matches_query("yumoo", &fields));
    assert!(!matches_query("heyboss yumoo", &fields));
}

#[test]
fn a_node_is_busy_from_eighty_percent_of_its_slots() {
    let mut node = directory(1).nodes.remove(0);
    let mut at = |used, cap| {
        node.active_tunnels = used;
        node.max_active_tunnels = cap;
        busy(&node)
    };
    assert!(at(Some(183), Some(200)));
    assert!(at(Some(160), Some(200)));
    assert!(!at(Some(159), Some(200)));
    assert!(at(Some(0), Some(0)));
    assert!(!at(None, Some(200)));
    assert!(!at(Some(5), None));
}
