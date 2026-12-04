use super::{Cached, Repo, TTL_MS, read, write};

#[test]
fn a_count_is_fresh_for_six_hours_and_from_the_future() {
    let c = Cached {
        count: 777,
        at: 1_000,
    };
    assert!(c.fresh(1_000));
    assert!(c.fresh(1_000 + TTL_MS - 1));
    assert!(!c.fresh(1_000 + TTL_MS));
    assert!(c.fresh(0), "a clock set back keeps the count");
}

#[test]
fn only_a_whole_non_negative_count_is_accepted() {
    let parse = |s: &str| {
        serde_json::from_str::<Repo>(s)
            .ok()
            .map(|r| r.stargazers_count)
    };
    assert_eq!(
        parse(r#"{"stargazers_count":777,"name":"nport"}"#),
        Some(777)
    );
    assert_eq!(parse(r#"{"stargazers_count":0}"#), Some(0));
    for bad in [
        r#"{"stargazers_count":null}"#,
        r#"{"stargazers_count":-1}"#,
        r#"{"stargazers_count":1.5}"#,
        r#"{"stargazers_count":"777"}"#,
        r#"{"message":"Not Found"}"#,
    ] {
        assert_eq!(parse(bad), None, "{bad}");
    }
}

#[test]
fn the_cache_round_trips_and_a_malformed_one_is_none() {
    let dir = std::env::temp_dir().join(format!("nport-stars-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("stars.json");
    assert_eq!(read(&path), None);
    write(&path, Cached { count: 12, at: 34 });
    assert_eq!(read(&path), Some(Cached { count: 12, at: 34 }));
    std::fs::write(&path, "{\"count\":-3}").unwrap();
    assert_eq!(read(&path), None);
    let _ = std::fs::remove_dir_all(&dir);
}
