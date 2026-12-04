//! The Settings rules (spec §3.6, the old `nport/main:apps/desktop/src/lib/settings-state.ts`).
//!
//! [`check_backend`] mirrors `Backend::parse` in `crates/core/src/api.rs` so Settings cannot save a
//! config the CLI then refuses (UI-12). Both are held to `crates/core/tests/fixtures/backends.json`.

/// Why an address was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    NoScheme,
    UnsupportedScheme,
    NoHost,
    BadPort,
    BadAddress,
}

impl Rejection {
    /// English only, as in the old app (spec §9 item 10).
    pub const fn reason(self) -> &'static str {
        match self {
            Rejection::NoScheme => "Needs a scheme — https://api.nport.link",
            Rejection::UnsupportedScheme => "Only http:// and https:// work",
            Rejection::NoHost => "Needs a host after the scheme",
            Rejection::BadPort => "That port is not a number between 0 and 65535",
            Rejection::BadAddress => "That IPv6 address is missing its closing bracket",
        }
    }
}

/// `Ok(None)` for blank (the built-in default), `Ok(Some(trimmed))` for an address the parser
/// accepts, else why not. The trimmed value is what gets saved (defect 162).
pub fn check_backend(raw: &str) -> Result<Option<String>, Rejection> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let (scheme, rest) = trimmed.split_once("://").ok_or(Rejection::NoScheme)?;
    if scheme != "http" && scheme != "https" {
        return Err(Rejection::UnsupportedScheme);
    }
    let authority = rest.split_once('/').map_or(rest, |(a, _)| a);
    if authority.is_empty() {
        return Err(Rejection::NoHost);
    }
    if let Some(bracketed) = authority.strip_prefix('[') {
        let (inside, after) = bracketed.split_once(']').ok_or(Rejection::BadAddress)?;
        if inside.is_empty() {
            return Err(Rejection::NoHost);
        }
        if !after.is_empty() {
            check_port(after.strip_prefix(':').ok_or(Rejection::BadAddress)?)?;
        }
    } else if let Some((host, port)) = authority.rsplit_once(':') {
        if host.is_empty() {
            return Err(Rejection::NoHost);
        }
        check_port(port)?;
    }
    Ok(Some(trimmed.to_owned()))
}

/// Digits only: `u16::from_str` alone would also take `+80`.
fn check_port(port: &str) -> Result<(), Rejection> {
    if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok() {
        Ok(())
    } else {
        Err(Rejection::BadPort)
    }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
