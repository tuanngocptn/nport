//! The window's own words, in the three languages the CLI speaks (spec §5).
//!
//! `catalogue.rs` holds the strings; a missing translation is a compile error because each language
//! is an exhaustive `match` over [`Key`]. `{name}` placeholders and a `{one, other}` plural are the
//! whole feature set — no string needs more.

mod catalogue;
pub mod errors;

pub use catalogue::Key;

/// One entry: one string, or two forms chosen by `count == 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phrase {
    One(&'static str),
    Plural {
        one: &'static str,
        other: &'static str,
    },
}

/// A language NPort speaks. The same three as `crates/cli`, because the Language control writes the
/// config file the CLI reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    #[default]
    En,
    Vi,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::Vi, Lang::Es];

    /// The bare BCP-47 tag, as written to `config.toml`.
    pub const fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Vi => "vi",
            Lang::Es => "es",
        }
    }

    /// Parses a tag the way the CLI's `Lang::parse` does: `vi`, `vi-VN` and `vi_VN.UTF-8` all mean
    /// Vietnamese. `None` for anything else, so a caller can keep looking down its chain.
    pub fn parse(tag: &str) -> Option<Lang> {
        let before_encoding = tag.split(['.', '@']).next().unwrap_or(tag);
        let primary = before_encoding
            .split(['-', '_'])
            .next()
            .unwrap_or(before_encoding);
        match primary.trim().to_lowercase().as_str() {
            "en" => Some(Lang::En),
            "vi" => Some(Lang::Vi),
            "es" => Some(Lang::Es),
            _ => None,
        }
    }

    fn phrase(self, key: Key) -> Phrase {
        match self {
            Lang::En => catalogue::en(key),
            Lang::Vi => catalogue::vi(key),
            Lang::Es => catalogue::es(key),
        }
    }
}

/// A value for a `{name}` placeholder.
pub type Var<'a> = (&'a str, String);

/// The words for `key` in `lang`, unfilled.
pub fn t(lang: Lang, key: Key) -> String {
    text(lang, key, &[])
}

/// The words for `key` in `lang`, with `{name}` filled from `vars`. A `count` var picks the plural
/// form. A placeholder with no var is left visible: a visible `{count}` is a bug report, a gap is a
/// mystery.
pub fn text(lang: Lang, key: Key, vars: &[Var<'_>]) -> String {
    let chosen = match lang.phrase(key) {
        Phrase::One(s) => s,
        Phrase::Plural { one, other } => {
            let is_one = vars
                .iter()
                .any(|(name, value)| *name == "count" && value == "1");
            if is_one { one } else { other }
        }
    };
    fill(chosen, vars)
}

fn fill(template: &str, vars: &[Var<'_>]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let name = &after[..close];
        match vars.iter().find(|(n, _)| *n == name) {
            Some((_, value)) => out.push_str(value),
            None => {
                out.push('{');
                out.push_str(name);
                out.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// A piece of a phrase that holds non-text things (a code span, a link).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    Text(String),
    /// A `{name}` the caller renders itself.
    Slot(String),
}

/// Splits a phrase on the placeholders named in `slots`, so the translation — not the layout code —
/// decides where each slot lands. Placeholders in neither `vars` nor `slots` stay literal.
pub fn parts(lang: Lang, key: Key, slots: &[&str], vars: &[Var<'_>]) -> Vec<Piece> {
    fn push_text(pieces: &mut Vec<Piece>, text: &str) {
        if text.is_empty() {
            return;
        }
        match pieces.last_mut() {
            Some(Piece::Text(last)) => last.push_str(text),
            _ => pieces.push(Piece::Text(text.to_owned())),
        }
    }

    let filled = text(lang, key, vars);
    let mut pieces = Vec::new();
    let mut rest = filled.as_str();
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { break };
        let name = &after[..close];
        let end = open + 1 + close + 1;
        if slots.contains(&name) {
            push_text(&mut pieces, &rest[..open]);
            pieces.push(Piece::Slot(name.to_owned()));
        } else {
            // Not a slot: it stays literal, as `text` left it.
            push_text(&mut pieces, &rest[..end]);
        }
        rest = &rest[end..];
    }
    push_text(&mut pieces, rest);
    pieces
}

#[cfg(test)]
mod mod_tests;
