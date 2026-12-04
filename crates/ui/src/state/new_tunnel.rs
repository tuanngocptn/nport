//! The New Tunnel form's rules (spec §3.2, the old `nport/main:apps/desktop/src/lib/new-tunnel.ts`): the port and subdomain checks,
//! whether Start is allowed, and the CLI command that mirrors the form.
//!
//! The subdomain rules are `nport_contract`'s, not restated here (ADR-0045): the server validates
//! against the same ones. The check is advisory — the server normalizes again and decides.

use nport_contract::subdomain::{RejectionReason, check_subdomain};

use crate::i18n::Key;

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

/// The same tunnel as a command to paste. The subdomain is the **raw** request, exactly what is
/// sent — a normalized one would print a command that differs from the one being run.
pub fn equivalent_command(
    port: &str,
    subdomain: &str,
    backend: Option<&str>,
    registry: Option<&str>,
) -> String {
    let mut parts = vec!["nport".to_owned()];
    parts.push(match check_port(port) {
        PortCheck::Ok(n) => n.to_string(),
        _ => "<port>".to_owned(),
    });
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

#[cfg(test)]
#[path = "new_tunnel_tests.rs"]
mod tests;
