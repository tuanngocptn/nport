use super::{Key, Lang, Piece, parts, t, text};

#[derive(serde::Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

#[derive(serde::Deserialize)]
struct Case {
    tag: String,
    lang: Option<String>,
    why: String,
}

/// The corpus `apps/cli`'s `Lang::parse` reads too, so the two parsers cannot drift (UI-23).
#[test]
fn parses_every_case_in_the_shared_corpus() {
    let raw = include_str!("../../../cli/tests/fixtures/lang-tags.json");
    let corpus: Corpus = serde_json::from_str(raw).unwrap();
    assert!(corpus.cases.len() >= 20);
    for case in corpus.cases {
        let got = Lang::parse(&case.tag).map(Lang::tag);
        assert_eq!(got, case.lang.as_deref(), "{:?}: {}", case.tag, case.why);
    }
}

#[test]
fn fills_placeholders() {
    let s = text(
        Lang::En,
        Key::SlotsRemaining,
        &[("free", "1".into()), ("total", "3".into())],
    );
    assert!(
        s.contains('1') && s.contains('3') && !s.contains('{'),
        "{s}"
    );
}

#[test]
fn picks_the_plural_form_on_count() {
    let one = text(
        Lang::En,
        Key::AutoCleanup,
        &[("count", "1".into()), ("hours", "1".into())],
    );
    let many = text(
        Lang::En,
        Key::AutoCleanup,
        &[("count", "4".into()), ("hours", "4".into())],
    );
    assert!(one.contains("1 hour") && !one.contains("hours"), "{one}");
    assert!(many.contains("4 hours"), "{many}");
}

#[test]
fn leaves_a_placeholder_nobody_supplied() {
    let s = text(Lang::En, Key::SlotsRemaining, &[("free", "1".into())]);
    assert!(s.contains("{total}"), "{s}");
}

#[test]
fn parts_lets_the_translation_place_the_slots() {
    for lang in Lang::ALL {
        let pieces = parts(lang, Key::BackendHint, &["file", "cmd"], &[]);
        assert!(pieces.contains(&Piece::Slot("file".into())), "{lang:?}");
        assert!(pieces.contains(&Piece::Slot("cmd".into())), "{lang:?}");
        // Adjacent text is merged, never two text pieces in a row.
        assert!(
            pieces
                .windows(2)
                .all(|w| !matches!(w, [Piece::Text(_), Piece::Text(_)]))
        );
    }
}

#[test]
fn no_language_is_left_as_a_copy_of_the_english() {
    // Words that are genuinely the same, each a deliberate claim (old i18n.test.ts, UI-49, defect 148).
    // Technical terms stay in English in every language (ADR-0107), so a label that
    // is only the term is the English on purpose.
    let same_vi = [
        Key::NavTunnels,
        Key::TitleTunnels,
        Key::FilterApi,
        Key::TargetLoopback,
        Key::NavInspector,
        Key::TitleInspector,
        Key::Region,
        Key::Latency,
        Key::TabRequest,
        Key::TabResponse,
        Key::ForwardHost,
        Key::Backend,
        Key::Registry,
        Key::Capacity,
    ];
    let same_es = [
        Key::NavInspector,
        Key::TitleInspector,
        Key::FilterApi,
        Key::TimingTotal,
        Key::Backend,
        Key::TargetLoopback,
        Key::Reqs,
        Key::NavTunnels,
        Key::TitleTunnels,
        Key::Capacity,
        Key::NavNodes,
        Key::TitleNodes,
        Key::RelayNodes,
        Key::Region,
        Key::Latency,
        Key::TabRequest,
        Key::TabResponse,
        Key::ForwardHost,
        Key::Registry,
    ];
    let same_vibe = [
        Key::FilterApi,
        Key::TargetLoopback,
        Key::Copy,
        Key::TabRequest,
        Key::TabResponse,
        Key::NavInspector,
        Key::TitleInspector,
        Key::Region,
        Key::ForwardHost,
        Key::Backend,
        Key::Registry,
        Key::Capacity,
    ];
    for (lang, allowed) in [
        (Lang::Vi, &same_vi[..]),
        (Lang::Es, &same_es[..]),
        (Lang::Vibe, &same_vibe[..]),
    ] {
        let copied: Vec<_> = Key::ALL
            .iter()
            .filter(|k| t(lang, **k) == t(Lang::En, **k) && !allowed.contains(k))
            .map(|k| k.name())
            .collect();
        assert!(copied.is_empty(), "{lang:?} copies English for {copied:?}");
    }
}

/// The playful Vietnamese is its own voice, not the plain one with a new name.
#[test]
fn vibe_is_not_plain_vietnamese_renamed() {
    let copied = Key::ALL
        .iter()
        .filter(|k| t(Lang::Vibe, **k) == t(Lang::Vi, **k))
        .count();
    // Some words are the same either way (`Hôm nay`, `Khu vực`); most should not be.
    assert!(
        copied * 5 < Key::ALL.len(),
        "{copied} of {} keys read the same in vibe and vi",
        Key::ALL.len()
    );
}

/// The meter counts what is *used*; a label promising availability contradicts the number (UI-18).
#[test]
fn the_capacity_label_never_claims_availability() {
    let words: [(Lang, &[&str]); 4] = [
        (Lang::En, &["available", "remaining", "free", "left"]),
        (Lang::Vi, &["còn", "trống", "khả dụng"]),
        (Lang::Vibe, &["còn", "trống", "khả dụng", "rảnh"]),
        (Lang::Es, &["disponible", "restante", "libre"]),
    ];
    for (lang, banned) in words {
        let label = t(lang, Key::NetworkCapacity).to_lowercase();
        for word in banned {
            assert!(!label.contains(word), "{lang:?}: {label:?} says {word:?}");
        }
    }
    let remaining = text(
        Lang::Es,
        Key::SlotsRemaining,
        &[("free", "1".into()), ("total", "3".into())],
    )
    .to_lowercase();
    assert!(
        remaining.contains("disponibles"),
        "the control case stopped holding: {remaining}"
    );
}

/// Spec §6: a key nothing draws is a string the old app had and this one lost. Reads the source
/// rather than the window, because some keys only appear in states a test would have to stage.
#[test]
fn every_key_is_used_outside_the_catalogue() {
    fn sources(dir: &std::path::Path, out: &mut String) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n != "i18n") {
                    sources(&path, out);
                }
            } else if path.extension().is_some_and(|e| e == "rs")
                && !path.to_string_lossy().ends_with("_tests.rs")
            {
                out.push_str(&std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    let mut code = String::new();
    sources(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut code,
    );
    // Kept so the catalogue stays the old app's, each with the reason nothing draws it.
    let unused_on_purpose = [
        // The old app's fallback for a reason it did not know; `RejectionReason` is a closed enum.
        Key::NotAValidName,
        // Shown when copying fails, and egui's `copy_text` reports nothing.
        Key::SelectIt,
    ];
    let used = |key: &Key| {
        let name = format!("Key::{key:?}");
        // Followed by a non-identifier character, so `Key::Foo` does not count for `Key::FooBar`.
        code.match_indices(&name).any(|(i, _)| {
            code[i + name.len()..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_alphanumeric() && c != '_')
        })
    };
    let unused: Vec<_> = Key::ALL
        .iter()
        .filter(|key| !unused_on_purpose.contains(key) && !used(key))
        .collect();
    assert!(unused.is_empty(), "keys no screen uses: {unused:?}");
    for key in &unused_on_purpose {
        assert!(!used(key), "{key:?} is used now: drop it from the list");
    }
}

#[test]
fn an_os_locale_maps_to_a_language_and_vietnamese_to_the_vibe() {
    assert_eq!(Lang::from_locale("vi-VN"), Some(Lang::Vibe));
    assert_eq!(Lang::from_locale("es-ES"), Some(Lang::Es));
    assert_eq!(Lang::from_locale("en-VN"), Some(Lang::En));
    assert_eq!(Lang::from_locale("de-DE"), None);
}

/// Technical terms stay English in every language (ADR-0107): these are the translations of them
/// that were tried first and read worse than the word every developer already knows.
#[test]
fn technical_terms_stay_in_english() {
    const TRANSLATED_JARGON: &[&str] = &[
        "đường hầm",
        "hầm",
        "tên miền con",
        "tên miền phụ",
        "máy chủ",
        "cổng ",
        "trạm",
        "danh bạ",
        "túnel",
        "subdominio",
        "nodo",
        "puerto",
        "servidor",
        "petición",
        "cabecera",
        "plano de control",
    ];
    let mut sentences: Vec<String> = Vec::new();
    for lang in [Lang::Vibe, Lang::Vi, Lang::Es] {
        sentences.extend(Key::ALL.iter().map(|key| t(lang, *key)));
        sentences.extend(
            nport_contract::ErrorCode::ALL
                .iter()
                .map(|code| super::errors::describe(lang, *code).to_owned()),
        );
    }
    for sentence in sentences {
        let lower = sentence.to_lowercase();
        for word in TRANSLATED_JARGON {
            assert!(
                !lower.contains(word),
                "{word:?} should stay English in: {sentence}"
            );
        }
    }
}

/// Users read "server", never "node" (ADR-0109): they do not know what a node is. Code spans and
/// the `--node` flag are identifiers a user types, so they are the only place the word may appear.
#[test]
fn no_user_facing_string_says_node() {
    let mut sentences: Vec<String> = Vec::new();
    for lang in Lang::ALL {
        sentences.extend(Key::ALL.iter().map(|key| t(lang, *key)));
        sentences.extend(
            nport_contract::ErrorCode::ALL
                .iter()
                .map(|code| super::errors::describe(lang, *code).to_owned()),
        );
    }
    for sentence in sentences {
        // Every odd backtick-separated piece is a code span.
        let prose: String = sentence.split('`').step_by(2).collect::<Vec<_>>().join(" ");
        let prose = prose.replace("--node", " ");
        for word in prose.split(|c: char| !c.is_alphanumeric()) {
            let word = word.to_lowercase();
            assert!(
                !["node", "nodes", "nodo", "nodos"].contains(&word.as_str()),
                "{word:?} is not a user word, say server: {sentence}"
            );
        }
    }
}
