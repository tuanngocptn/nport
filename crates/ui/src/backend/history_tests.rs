use super::*;

fn session(subdomain: &str, at: u64) -> Session {
    Session {
        url: format!("https://{subdomain}.nport.link"),
        subdomain: subdomain.to_owned(),
        local_port: 3000,
        local_host: None,
        requests: None,
        at,
    }
}

#[test]
fn newest_session_is_first() {
    let sessions = upsert(vec![session("a", 1)], session("b", 2));
    assert_eq!(sessions[0].subdomain, "b");
    assert_eq!(sessions[1].subdomain, "a");
}

#[test]
fn reopening_a_subdomain_moves_its_row_rather_than_adding_one() {
    let sessions = upsert(vec![session("a", 1), session("b", 2)], session("b", 3));
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions[0].subdomain, "b");
    assert_eq!(sessions[0].at, 3);
}

#[test]
fn keeps_at_most_fifty_and_drops_the_oldest() {
    let mut sessions = Vec::new();
    for index in 0..(KEEP + 10) {
        sessions = upsert(sessions, session(&format!("s{index}"), index as u64));
    }
    assert_eq!(sessions.len(), 50);
    assert_eq!(sessions[0].subdomain, format!("s{}", KEEP + 9));
    assert_eq!(sessions[KEEP - 1].subdomain, "s10");
}

#[test]
fn records_a_count_against_the_matching_row_only() {
    let mut sessions = vec![session("a", 1), session("b", 2)];
    set_requests(&mut sessions, "b", 412);
    assert_eq!(sessions[1].requests, Some(412));
    assert_eq!(sessions[0].requests, None);
}

#[test]
fn a_count_for_an_unlisted_session_changes_nothing() {
    let mut sessions = vec![session("a", 1)];
    set_requests(&mut sessions, "gone", 9);
    assert_eq!(sessions, vec![session("a", 1)]);
}

#[test]
fn a_missing_or_malformed_file_is_an_empty_history() {
    let dir = std::env::temp_dir().join(format!("nport-ui-history-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(load(&dir.join("missing.json")), Vec::new());

    let bad = dir.join("bad.json");
    std::fs::write(&bad, "{ not json").unwrap();
    assert_eq!(load(&bad), Vec::new());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The old app's file must still read: camelCase keys, `requests` null.
#[test]
fn saves_and_loads_the_old_apps_camel_case_shape() {
    let dir = std::env::temp_dir().join(format!("nport-ui-history-rt-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("history.json");
    let sessions = vec![session("a", 1)];
    save(&path, &sessions);

    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(r#""localPort": 3000"#), "{text}");
    assert!(text.contains(r#""requests": null"#), "{text}");
    assert_eq!(load(&path), sessions);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn counters_report_what_was_counted_and_only_once() {
    let counters = Counters::default();
    let counter = Arc::new(AtomicU64::new(0));
    counters.insert("myapp".to_owned(), Arc::clone(&counter));
    counter.fetch_add(3, Ordering::Relaxed);

    assert_eq!(counters.take("myapp"), Some(3));
    assert_eq!(counters.take("myapp"), None);
}
