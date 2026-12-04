use std::time::Duration;

use nport_contract::ErrorCode;

use super::*;

fn ex(id: u64, method: &str, url: &str, status: Option<u16>) -> Exchange {
    Exchange {
        id,
        method: method.into(),
        url: url.into(),
        status,
        duration: Duration::from_millis(12),
        ..Exchange::default()
    }
}

fn failed(id: u64, failure: Failure) -> Exchange {
    Exchange {
        failure: Some(failure),
        ..ex(id, "GET", "https://a.nport.link/", None)
    }
}

fn body(bytes: &[u8], total: u64) -> BodyPreview {
    BodyPreview {
        bytes: bytes.to_vec(),
        total,
    }
}

#[test]
fn path_drops_the_origin_and_the_query() {
    assert_eq!(
        path("https://myapp.nport.link/api/users?page=2"),
        "/api/users"
    );
    assert_eq!(path("https://myapp.nport.link/a/b#frag"), "/a/b");
    assert_eq!(path("http://localhost:3000/x?y=1#z"), "/x");
}

#[test]
fn path_of_a_bare_origin_is_the_root() {
    assert_eq!(path("https://myapp.nport.link"), "/");
    assert_eq!(path("https://myapp.nport.link?q=1"), "/");
}

#[test]
fn path_of_an_unparsable_url_is_the_raw_string() {
    for raw in [
        "/api/users?page=2",
        "not a url",
        "",
        "://nohost",
        "https:///nohost",
        "1http://x/y",
        "ht tp://x/y",
    ] {
        assert_eq!(path(raw), raw);
    }
}

#[test]
fn all_matches_everything() {
    assert!(Filter::All.matches(&ex(1, "GET", "https://a/", Some(200))));
    assert!(Filter::All.matches(&failed(2, Failure::CutShort)));
}

#[test]
fn api_matches_paths_under_api_only() {
    assert!(Filter::Api.matches(&ex(1, "GET", "https://a/api/users?page=2", Some(200))));
    assert!(Filter::Api.matches(&ex(2, "GET", "https://a/api", Some(200))));
    assert!(!Filter::Api.matches(&ex(3, "GET", "https://a/assets/app.css", Some(304))));
    // The query is not the path.
    assert!(!Filter::Api.matches(&ex(4, "GET", "https://a/x?next=/api", Some(200))));
}

#[test]
fn errors_are_failures_and_statuses_from_400() {
    assert!(Filter::Errors.matches(&ex(1, "GET", "https://a/", Some(400))));
    assert!(Filter::Errors.matches(&ex(2, "DELETE", "https://a/", Some(500))));
    assert!(!Filter::Errors.matches(&ex(3, "GET", "https://a/", Some(302))));
    assert!(!Filter::Errors.matches(&ex(4, "GET", "https://a/", Some(399))));
    assert!(Filter::Errors.matches(&failed(5, Failure::CutShort)));
    assert!(Filter::Errors.matches(&Exchange {
        failure: Some(Failure::CutShort),
        ..ex(6, "GET", "https://a/", Some(200))
    }));
}

#[test]
fn mutations_are_everything_but_get_in_any_case() {
    assert!(!Filter::Mutations.matches(&ex(1, "GET", "https://a/", Some(200))));
    assert!(!Filter::Mutations.matches(&ex(2, "get", "https://a/", Some(200))));
    for method in ["POST", "put", "DELETE", "PATCH", "HEAD", "OPTIONS"] {
        assert!(
            Filter::Mutations.matches(&ex(3, method, "https://a/", Some(200))),
            "{method}"
        );
    }
}

#[test]
fn methods_take_their_colour_and_anything_else_is_muted() {
    let muted = Color32::from_gray(1);
    assert_eq!(method_color("GET", muted), accent::GREEN);
    assert_eq!(method_color("post", muted), accent::BLUE);
    assert_eq!(method_color("PUT", muted), accent::ORANGE);
    assert_eq!(method_color("DELETE", muted), accent::RED);
    assert_eq!(method_color("PATCH", muted), accent::PURPLE);
    assert_eq!(method_color("HEAD", muted), muted);
}

#[test]
fn statuses_are_coloured_by_class_and_a_missing_one_is_red() {
    assert_eq!(status_color(None), accent::RED);
    assert_eq!(status_color(Some(503)), accent::RED);
    assert_eq!(status_color(Some(500)), accent::RED);
    assert_eq!(status_color(Some(404)), accent::ORANGE);
    assert_eq!(status_color(Some(400)), accent::ORANGE);
    assert_eq!(status_color(Some(304)), accent::GREEN);
    assert_eq!(status_color(Some(200)), accent::GREEN);
}

#[test]
fn a_missing_status_reads_failed_in_the_app_language() {
    assert_eq!(status_label(Some(200), Lang::En), "200");
    assert_eq!(status_label(None, Lang::En), "failed");
    assert_eq!(status_label(None, Lang::Vi), "thất bại");
}

#[test]
fn failures_are_spelled_as_the_old_app_did() {
    assert_eq!(
        failure_code(&Failure::Code(ErrorCode::LocalRequestFailed)),
        "LOCAL_REQUEST_FAILED"
    );
    assert_eq!(failure_code(&Failure::CutShort), "streamEnded");
}

#[test]
fn the_status_fact_names_the_failure() {
    assert_eq!(
        status_fact(&ex(1, "GET", "https://a/", Some(200)), Lang::En),
        "200"
    );
    assert_eq!(
        status_fact(
            &failed(2, Failure::Code(ErrorCode::LocalRequestFailed)),
            Lang::En
        ),
        "failed LOCAL_REQUEST_FAILED"
    );
}

#[test]
fn json_bodies_are_pretty_printed_with_two_spaces() {
    let (text, note) = body_text(&body(br#"{"id":"evt_1","ok":true}"#, 24), Lang::En);
    assert_eq!(text, "{\n  \"id\": \"evt_1\",\n  \"ok\": true\n}");
    assert_eq!(note, None);
}

#[test]
fn other_bodies_are_shown_as_received() {
    let (text, _) = body_text(&body(b"hello {not json", 15), Lang::En);
    assert_eq!(text, "hello {not json");
}

#[test]
fn non_utf8_bodies_are_lossy_not_dropped() {
    let (text, _) = body_text(&body(&[0xff, 0xfe, b'h', b'i'], 4), Lang::En);
    assert!(text.contains("hi"), "{text}");
}

#[test]
fn a_truncated_body_says_so_with_its_real_total() {
    let (text, note) = body_text(&body(b"abc", 40_000), Lang::En);
    assert_eq!(text, "abc");
    assert_eq!(note.as_deref(), Some("… truncated · 39.1 KB total"));
}

#[test]
fn a_truncated_json_body_is_shown_raw() {
    // Cut mid-object, it no longer parses, so it is not reformatted.
    let (text, note) = body_text(&body(br#"{"a":"#, 9_000), Lang::En);
    assert_eq!(text, r#"{"a":"#);
    assert!(note.is_some());
}

#[test]
fn selection_keeps_the_stored_id_while_the_filter_shows_it() {
    let (a, b, c) = (
        ex(3, "GET", "u", None),
        ex(2, "GET", "u", None),
        ex(1, "GET", "u", None),
    );
    let list = [&a, &b, &c];
    assert_eq!(select(&list, Some(2)).map(|e| e.id), Some(2));
}

#[test]
fn selection_falls_back_to_the_newest_row() {
    let (a, b) = (ex(3, "GET", "u", None), ex(2, "GET", "u", None));
    let list = [&a, &b];
    assert_eq!(select(&list, None).map(|e| e.id), Some(3));
    // A filter that hides the selection falls back to the top.
    assert_eq!(select(&list, Some(99)).map(|e| e.id), Some(3));
    assert_eq!(select(&[], Some(3)), None);
}

#[test]
fn anchored_scroll_top_follows_live_at_the_top_and_holds_still_below() {
    assert_eq!(anchored_scroll_top(400.0, 68.0), 468.0);
    assert_eq!(anchored_scroll_top(0.0, 68.0), 0.0);
    assert_eq!(anchored_scroll_top(5000.0, 34.0), 5034.0);
    assert_eq!(anchored_scroll_top(400.0, 0.0), 400.0);
    assert_eq!(anchored_scroll_top(-20.0, 68.0), 0.0);
    assert_eq!(anchored_scroll_top(400.0, -10.0), 400.0);
}

#[test]
fn inserted_height_is_the_previous_newest_rows_new_offset() {
    assert_eq!(inserted_height(Some(0), ROW_HEIGHT), 0.0);
    assert_eq!(inserted_height(Some(1), ROW_HEIGHT), 34.0);
    assert_eq!(inserted_height(Some(5), ROW_HEIGHT), 170.0);
    // A burst bigger than the ring pushed it out: leave the offset.
    assert_eq!(inserted_height(None, ROW_HEIGHT), 0.0);
}

#[test]
fn the_inserted_height_holds_when_the_ring_is_full() {
    // A full ring of 4: ids 4..1. Two arrive, two fall off; the length stays 4.
    let before: Vec<u64> = vec![4, 3, 2, 1];
    let after: Vec<u64> = vec![6, 5, 4, 3];
    assert_eq!(before.len(), after.len());
    let moved = after.iter().position(|id| *id == before[0]);
    assert_eq!(
        anchored_scroll_top(100.0, inserted_height(moved, ROW_HEIGHT)),
        168.0
    );
}

#[test]
fn epoch_ms_reads_wall_clock_time() {
    let at = UNIX_EPOCH + Duration::from_millis(1_754_000_000_123);
    assert_eq!(epoch_ms(at), Some(1_754_000_000_123));
    assert_eq!(epoch_ms(UNIX_EPOCH - Duration::from_secs(1)), None);
}
