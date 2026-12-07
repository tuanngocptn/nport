//! The New Tunnel form's rules (spec §3.2, the old `nport/main:apps/desktop/src/lib/new-tunnel.ts`): the port and subdomain checks,
//! whether Start is allowed, and the CLI command that mirrors the form.
//!
//! The subdomain rules are `nport_contract`'s, not restated here (ADR-0045): the server validates
//! against the same ones. The check is advisory — the server normalizes again and decides.

use nport_contract::subdomain::{RejectionReason, check_subdomain};

use crate::i18n::{Key, Lang, t, text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortCheck {
    Empty,
    NotANumber,
    OutOfRange,
    Ok(u16),
}

/// Ports are 1–65535. Parsed as the old app's `Number` did, so `"3000abc"` and `"80.5"` are not
/// numbers, and `"-1"` is a number out of range.
pub fn check_port(input: &str) -> PortCheck {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return PortCheck::Empty;
    }
    let Ok(n) = trimmed.parse::<f64>() else {
        return PortCheck::NotANumber;
    };
    if !n.is_finite() || n.fract() != 0.0 {
        return PortCheck::NotANumber;
    }
    if !(1.0..=65535.0).contains(&n) {
        return PortCheck::OutOfRange;
    }
    // In range and integral, so the cast is exact.
    PortCheck::Ok(n as u16)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubdomainCheck {
    /// Left blank: the server generates a name.
    Generated,
    /// The normalized name the server will try to claim.
    Ok(String),
    Rejected(RejectionReason),
}

pub fn check_requested_subdomain(input: &str) -> SubdomainCheck {
    if input.trim().is_empty() {
        return SubdomainCheck::Generated;
    }
    match check_subdomain(input) {
        Ok(name) => SubdomainCheck::Ok(name),
        Err(reason) => SubdomainCheck::Rejected(reason),
    }
}

/// The hint shown for a rejected name.
pub const fn reject_key(reason: RejectionReason) -> Key {
    match reason {
        RejectionReason::Empty => Key::RejectEmpty,
        RejectionReason::TooShort => Key::RejectTooShort,
        RejectionReason::TooLong => Key::RejectTooLong,
        RejectionReason::InvalidCharacters => Key::RejectInvalidCharacters,
        RejectionReason::LeadingOrTrailingHyphen => Key::RejectLeadingOrTrailingHyphen,
        RejectionReason::DoubleHyphenPrefix => Key::RejectDoubleHyphenPrefix,
        RejectionReason::Reserved => Key::RejectReserved,
        RejectionReason::ReservedPrefix => Key::RejectReservedPrefix,
    }
}

pub fn can_start(port: &str, subdomain: &str) -> bool {
    matches!(check_port(port), PortCheck::Ok(_))
        && !matches!(
            check_requested_subdomain(subdomain),
            SubdomainCheck::Rejected(_)
        )
}

/// A name to put in the field before Start, so the URL is known up front rather than on arrival.
///
/// Sent as an ordinary requested name. Not `nport-`: that prefix is the server's generated space
/// and reserved against clients. 64 bits, like the server's, so the URL is no easier to guess.
/// `None` leaves the field blank, and the server generates one as before.
pub fn suggested_subdomain() -> Option<String> {
    const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";
    let value = u64::from_le_bytes(random_bytes()?);
    // 13 symbols of 5 bits; the first draws from the top 4, so it is always a letter (a..p).
    let name = (0..13)
        .rev()
        .map(|i| char::from(ALPHABET[((value >> (i * 5)) & 0b11111) as usize]))
        .collect();
    Some(name)
}

#[cfg(feature = "native")]
fn random_bytes() -> Option<[u8; 8]> {
    let mut bytes = [0; 8];
    aws_lc_rs::rand::fill(&mut bytes).ok()?;
    Some(bytes)
}

// shortcut: the browser demo has no CSPRNG dependency and runs on the Fake backend, so its names
// only need to differ between opens; give it one if the demo ever reaches a real node.
#[cfg(not(feature = "native"))]
fn random_bytes() -> Option<[u8; 8]> {
    let now = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .ok()?;
    Some((now.as_nanos() as u64).to_le_bytes())
}

/// The host field as `--host` takes it: `None` for this machine, which is also what empty means.
pub fn requested_host(host: &str) -> Option<String> {
    let host = host.trim();
    (!host.is_empty() && host != "localhost").then(|| host.to_owned())
}

/// Where a tunnel forwards, as the user would write it: `localhost:3000`, `192.168.1.42:80`.
pub fn forward_target(host: Option<&str>, port: u16) -> String {
    format!("{}:{port}", host.unwrap_or("localhost"))
}

/// The same tunnel as a command to paste. The subdomain is the **raw** request, exactly what is
/// sent — a normalized one would print a command that differs from the one being run.
pub fn equivalent_command(
    port: &str,
    host: &str,
    subdomain: &str,
    backend: Option<&str>,
    registry: Option<&str>,
) -> String {
    let mut parts = vec!["nport".to_owned()];
    parts.push(match check_port(port) {
        PortCheck::Ok(n) => n.to_string(),
        _ => "<port>".to_owned(),
    });
    if let Some(host) = requested_host(host) {
        parts.extend(["--host".to_owned(), host]);
    }
    let subdomain = subdomain.trim();
    if !subdomain.is_empty() {
        parts.extend(["-s".to_owned(), subdomain.to_owned()]);
    }
    for (flag, value) in [("--backend", backend), ("--registry", registry)] {
        if let Some(value) = value.filter(|v| !v.is_empty()) {
            parts.extend([flag.to_owned(), value.to_owned()]);
        }
    }
    parts.join(" ")
}

/// A server's limits for its row in the domain dropdown, like `4h per tunnel · 3 at once · 20 per
/// hour`. A part the server did not report is left out; `None` when it reported none. A duration of
/// 0 is no time limit (ADR-0110).
pub fn limits_summary(
    lang: Lang,
    duration_ms: Option<u64>,
    at_once: Option<u64>,
    per_hour: Option<u64>,
) -> Option<String> {
    let duration = duration_ms.map(|ms| match ms {
        0 => t(lang, Key::NoTimeLimit),
        ms => text(lang, Key::LimitDuration, &[("time", hours_minutes(ms))]),
    });
    let count = |key, n: Option<u64>| n.map(|n| text(lang, key, &[("count", n.to_string())]));
    let parts: Vec<String> = [
        duration,
        count(Key::LimitAtOnce, at_once),
        count(Key::LimitPerHour, per_hour),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// `4h`, `30m`, `1h 30m`: short enough for a dropdown row, and read the same in every language.
fn hours_minutes(ms: u64) -> String {
    let minutes = (ms / 60_000).max(1);
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

#[cfg(test)]
#[path = "new_tunnel_tests.rs"]
mod tests;
