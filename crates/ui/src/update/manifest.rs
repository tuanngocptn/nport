//! The manifest (latest.json), and the two checks that make it safe to install what it names.
//!
//! Each build's entry is signed with NPort's own ed25519 key over `version`, `target` and `sha256`
//! together, so a signature for one build cannot vouch for another or for an older version. The key
//! is NPort's rather than Apple's or Microsoft's so the code-signing identity can change without
//! stranding every installed copy (`docs/DESKTOP_PORT.md` § 8).

use std::collections::BTreeMap;

use aws_lc_rs::digest;
use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

/// NPort's update key: ed25519, raw 32 bytes, base64. The private half is in the publisher's
/// Keychain (`scripts/desktop-release.mjs --keygen`), never in this repository (invariant 4).
pub const PUBLIC_KEY: &str = "0kAPoUIBqu9fICsQpjTY/xtqRGBVAvTf1aETlQCkccc=";

/// One channel's newest build.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Manifest {
    pub version: String,
    /// The release page, for a user who has to install by hand.
    pub page: String,
    /// Keyed by [`target`]'s names.
    pub platforms: BTreeMap<String, Artifact>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Artifact {
    pub url: String,
    /// Lowercase hex, as `shasum -a 256` prints it.
    pub sha256: String,
    /// Base64 ed25519 over [`signed_message`].
    pub signature: String,
}

/// Why an update was not installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Rejected {
    #[error("no build for this platform")]
    NoBuild,
    #[error("the signature does not verify")]
    Signature,
    #[error("the download does not match its hash")]
    Hash,
}

/// This build's platform, as the manifest names it. `None` where no build is published.
pub const fn target() -> Option<&'static str> {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("macos-aarch64")
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        Some("macos-x86_64")
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("windows-x86_64")
    } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
        Some("windows-aarch64")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("linux-x86_64")
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        Some("linux-aarch64")
    } else {
        None
    }
}

/// Exactly what the publisher signs. `scripts/desktop-release.mjs` builds the same string.
pub fn signed_message(version: &str, target: &str, sha256: &str) -> String {
    format!("nport-desktop-update\n{version}\n{target}\n{sha256}\n")
}

/// Whether the channel's `candidate` should replace `current`. Staging snapshots are named by commit
/// (`3.0.0-test.g1a2b3c4`), which semver orders by hash rather than by time, so on staging the build
/// the channel points at wins whenever it differs. Stable installs only a newer version.
pub fn wanted(channel: &str, current: &str, candidate: &str) -> bool {
    if channel == "staging" {
        candidate != current && semver::Version::parse(candidate).is_ok()
    } else {
        is_newer(current, candidate)
    }
}

/// Whether `candidate` is newer than `current` by semver. Anything unparseable is not newer, so a
/// bad manifest can never start a download.
pub fn is_newer(current: &str, candidate: &str) -> bool {
    match (
        semver::Version::parse(current),
        semver::Version::parse(candidate),
    ) {
        (Ok(current), Ok(candidate)) => candidate > current,
        _ => false,
    }
}

impl Manifest {
    /// This platform's build, once its signature checks out — before a byte of it is downloaded.
    ///
    /// # Errors
    ///
    /// [`Rejected::NoBuild`] or [`Rejected::Signature`].
    pub fn verified(&self, target: &str, public_key: &[u8]) -> Result<&Artifact, Rejected> {
        let artifact = self.platforms.get(target).ok_or(Rejected::NoBuild)?;
        let signature = STANDARD
            .decode(artifact.signature.trim())
            .map_err(|_| Rejected::Signature)?;
        let message = signed_message(&self.version, target, &artifact.sha256);
        UnparsedPublicKey::new(&ED25519, public_key)
            .verify(message.as_bytes(), &signature)
            .map_err(|_| Rejected::Signature)?;
        Ok(artifact)
    }
}

/// The downloaded bytes are the ones that were signed.
///
/// # Errors
///
/// [`Rejected::Hash`].
pub fn check_bytes(artifact: &Artifact, bytes: &[u8]) -> Result<(), Rejected> {
    let actual = digest::digest(&digest::SHA256, bytes);
    let hex: String = actual
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if hex == artifact.sha256.trim().to_ascii_lowercase() {
        Ok(())
    } else {
        Err(Rejected::Hash)
    }
}

/// [`PUBLIC_KEY`] as bytes. `None` only if the constant is not base64, which a test rules out.
pub fn public_key() -> Option<Vec<u8>> {
    STANDARD.decode(PUBLIC_KEY).ok()
}

#[cfg(test)]
#[path = "manifest_tests.rs"]
mod tests;
