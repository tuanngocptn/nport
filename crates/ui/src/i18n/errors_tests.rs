use std::collections::HashSet;

use nport_contract::ErrorCode;

use super::{GENERIC, describe};
use crate::i18n::Lang;

#[test]
fn every_code_has_its_own_sentence_in_every_language() {
    // The fallback exists for codes the contract adds later; a code that is already here and still
    // lands on it is a sentence somebody forgot to write.
    for lang in Lang::ALL {
        let mut seen = HashSet::new();
        for code in ErrorCode::ALL {
            let text = describe(lang, code);
            assert!(
                !GENERIC.contains(&text),
                "{lang:?} {code:?} has no sentence"
            );
            assert!(
                !text.contains(code.as_str()),
                "{lang:?} {code:?} repeats the code"
            );
            assert!(
                text.ends_with('.'),
                "{lang:?} {code:?} is not a sentence: {text}"
            );
            assert!(
                seen.insert(text),
                "{lang:?} says the same thing for two codes: {text}"
            );
        }
    }
}

#[test]
fn a_translation_is_not_the_english_left_in_place() {
    for code in ErrorCode::ALL {
        let en = describe(Lang::En, code);
        assert_ne!(describe(Lang::Vi, code), en, "{code:?} untranslated in vi");
        assert_ne!(describe(Lang::Es, code), en, "{code:?} untranslated in es");
        assert_ne!(
            describe(Lang::Vibe, code),
            en,
            "{code:?} untranslated in vibe"
        );
        assert_ne!(
            describe(Lang::Vibe, code),
            describe(Lang::Vi, code),
            "{code:?} in vibe is plain vi copied"
        );
    }
}
