use serde::Deserialize;

use super::*;

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    input: String,
    valid: bool,
    saves: Option<String>,
    why: String,
}

fn corpus() -> Corpus {
    serde_json::from_str(include_str!("../../../core/tests/fixtures/backends.json"))
        .expect("the shared corpus parses")
}

#[test]
fn reads_a_corpus_that_still_has_its_cases() {
    assert!(corpus().cases.len() >= 20);
}

#[test]
fn accepts_exactly_what_the_parser_accepts_except_where_the_fixture_says_it_normalises() {
    for case in corpus().cases {
        let expected = match (&case.saves, case.valid) {
            (Some(saves), _) => Some(saves.clone()),
            (None, true) => Some(case.input.clone()),
            (None, false) => None,
        };
        assert_eq!(
            check_backend(&case.input).ok().flatten(),
            expected,
            "{:?} — {}",
            case.input,
            case.why
        );
    }
}

#[test]
fn only_ever_hands_the_save_path_a_string_the_parser_accepts() {
    for case in corpus().cases {
        if let Ok(Some(value)) = check_backend(&case.input) {
            assert!(
                nport_core::api::Api::new(&value).is_ok(),
                "{value:?} saved but core refuses it"
            );
        }
    }
}

#[test]
fn accepts_the_spec_examples() {
    for ok in [
        "https://api.nport.link",
        "http://localhost:8787",
        "https://example.test/nport",
        "http://[::1]:8787",
        "http://[::1]",
        "https://[2001:db8::1]/nport",
        "http://localhost:65535",
    ] {
        assert_eq!(check_backend(ok), Ok(Some(ok.to_owned())), "{ok}");
    }
}

#[test]
fn treats_blank_as_the_built_in_default() {
    assert_eq!(check_backend(""), Ok(None));
    assert_eq!(check_backend("   "), Ok(None));
}

#[test]
fn names_why_an_address_is_refused() {
    use Rejection::*;
    for (input, reason) in [
        ("api.nport.link", NoScheme),
        ("ftp://api.nport.link", UnsupportedScheme),
        ("wss://api.nport.link", UnsupportedScheme),
        ("https://", NoHost),
        ("https:///v1", NoHost),
        ("http://:8787", NoHost),
        ("http://[]:80", NoHost),
        ("http://[::1", BadAddress),
        ("http://[::1]x", BadAddress),
        ("http://[::1]:port", BadPort),
        ("http://localhost:port", BadPort),
        ("http://localhost:65536", BadPort),
        ("http://localhost:", BadPort),
        ("http://localhost:+80", BadPort),
    ] {
        assert_eq!(check_backend(input), Err(reason), "{input}");
    }
}

#[test]
fn every_reason_has_its_own_english_sentence() {
    use Rejection::*;
    let all = [NoScheme, UnsupportedScheme, NoHost, BadPort, BadAddress];
    for (i, a) in all.iter().enumerate() {
        assert!(!a.reason().is_empty());
        for b in &all[i + 1..] {
            assert_ne!(a.reason(), b.reason());
        }
    }
    assert_eq!(NoScheme.reason(), "Needs a scheme — https://api.nport.link");
}
