//! Inspector rules (spec §3.3, the old `nport/main:apps/desktop/src/lib/exchange-state.ts`): filters, the path column, colours,
//! body text, selection and scroll anchoring. Pure, so each is a unit test.

use std::time::{SystemTime, UNIX_EPOCH};

use egui::Color32;
use nport_core::inspector::{BodyPreview, Failure};

use crate::backend::Exchange;
use crate::format;
use crate::i18n::{self, Key, Lang};
use crate::theme::accent;

/// Every list row is one line, so one height (spec §3.3): what `show_rows` virtualizes on.
pub const ROW_HEIGHT: f32 = 34.0;

/// The filter segments. The values stay English internally; only the labels translate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Api,
    Errors,
    Mutations,
}

impl Filter {
    pub const ALL: [Filter; 4] = [Filter::All, Filter::Api, Filter::Errors, Filter::Mutations];

    pub const fn key(self) -> Key {
        match self {
            Filter::All => Key::FilterAll,
            Filter::Api => Key::FilterApi,
            Filter::Errors => Key::FilterErrors,
            Filter::Mutations => Key::FilterMutations,
        }
    }

    /// Errors: a failure, or a status ≥ 400 (a 302 is not an error; a failure without a status is).
    pub fn matches(self, exchange: &Exchange) -> bool {
        match self {
            Filter::All => true,
            Filter::Api => path(&exchange.url).starts_with("/api"),
            Filter::Errors => exchange.failure.is_some() || exchange.status.unwrap_or(0) >= 400,
            Filter::Mutations => !exchange.method.eq_ignore_ascii_case("GET"),
        }
    }
}

/// The URL's path without query or fragment. Anything that is not `scheme://host…` comes back
/// unchanged — a row with a raw URL beats a panic (spec §3.3: never throw).
pub fn path(url: &str) -> &str {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url;
    };
    let scheme_ok = scheme
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    if !scheme_ok || authority_end == 0 {
        return url;
    }
    let after = &rest[authority_end..];
    let path = &after[..after.find(['?', '#']).unwrap_or(after.len())];
    // `new URL("https://h?q").pathname` is "/".
    if path.is_empty() { "/" } else { path }
}

/// GET green, POST blue, PUT orange, DELETE red, PATCH purple, anything else `muted`.
pub fn method_color(method: &str, muted: Color32) -> Color32 {
    match method.to_ascii_uppercase().as_str() {
        "GET" => accent::GREEN,
        "POST" => accent::BLUE,
        "PUT" => accent::ORANGE,
        "DELETE" => accent::RED,
        "PATCH" => accent::PURPLE,
        _ => muted,
    }
}

/// No status (it failed) and 5xx are red, 4xx orange, the rest green.
pub fn status_color(status: Option<u16>) -> Color32 {
    match status {
        None => accent::RED,
        Some(s) if s >= 500 => accent::RED,
        Some(s) if s >= 400 => accent::ORANGE,
        Some(_) => accent::GREEN,
    }
}

/// The status column: the number, or `failed` when the origin never answered.
pub fn status_label(status: Option<u16>, lang: Lang) -> String {
    status.map_or_else(|| i18n::t(lang, Key::Failed), |s| s.to_string())
}

/// A failure as the old app spelled it: the registry code, or `streamEnded` for a cut stream.
pub fn failure_code(failure: &Failure) -> &'static str {
    match failure {
        Failure::Code(code) => code.as_str(),
        Failure::CutShort => "streamEnded",
    }
}

/// A failure in words, for the status fact's tooltip (D18): the code alone tells a user nothing.
pub fn failure_text(failure: &Failure, lang: Lang) -> String {
    match failure {
        Failure::Code(code) => i18n::errors::describe(lang, *code).to_owned(),
        Failure::CutShort => i18n::t(lang, Key::StreamCutShort),
    }
}

/// The meta row's first fact: the status (or `failed`), then the failure code if there is one.
pub fn status_fact(exchange: &Exchange, lang: Lang) -> String {
    let status = status_label(exchange.status, lang);
    match &exchange.failure {
        Some(failure) => format!("{status} {}", failure_code(failure)),
        None => status,
    }
}

pub fn duration_ms(exchange: &Exchange) -> u128 {
    exchange.duration.as_millis()
}

/// Epoch ms of `at`, for the locale formatters. `None` before 1970, which nothing real is.
pub fn epoch_ms(at: SystemTime) -> Option<i64> {
    at.duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
}

/// A body as shown: pretty JSON (2-space indent) when it parses, else the bytes as lossy UTF-8.
/// The second value is the muted `bodyTruncated` note, when bytes were dropped.
pub fn body_text(body: &BodyPreview, lang: Lang) -> (String, Option<String>) {
    let text = serde_json::from_slice::<serde_json::Value>(&body.bytes)
        .ok()
        .and_then(|json| serde_json::to_string_pretty(&json).ok())
        .unwrap_or_else(|| String::from_utf8_lossy(&body.bytes).into_owned());
    let note = body.truncated().then(|| {
        i18n::text(
            lang,
            Key::BodyTruncated,
            &[("total", format::bytes(body.total))],
        )
    });
    (text, note)
}

/// The current row: the stored id if the filter still shows it, else the newest, else none.
pub fn select<'a>(filtered: &[&'a Exchange], selected: Option<u64>) -> Option<&'a Exchange> {
    selected
        .and_then(|id| filtered.iter().find(|e| e.id == id))
        .or_else(|| filtered.first())
        .copied()
}

/// How far new rows pushed the old ones down: the previous newest row's new offset. `moved` is its
/// index in the filtered list now; `None` (a burst bigger than the ring) leaves the offset alone.
pub fn inserted_height(moved: Option<usize>, row_height: f32) -> f32 {
    moved.map_or(0.0, |m| m as f32 * row_height)
}

/// At the top the list follows live; scrolled down, it moves by what was inserted so the rows under
/// the viewport stay put.
pub fn anchored_scroll_top(top: f32, inserted: f32) -> f32 {
    if top <= 0.0 {
        0.0
    } else {
        top + inserted.max(0.0)
    }
}

#[cfg(test)]
#[path = "exchanges_tests.rs"]
mod tests;
