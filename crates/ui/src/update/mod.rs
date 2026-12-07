//! The desktop app updates itself (ADR-0082).
//!
//! A packaged build knows its **channel** (`NPORT_DESKTOP_CHANNEL`, set by the packaging scripts) and
//! reads latest.json from that channel's GitHub release. A newer version is downloaded, checked
//! against NPort's own ed25519 key, and unpacked beside the installed app. It is swapped in, and the
//! app restarted, **only when no tunnel is running** — a restart would kill a URL someone is using.
//! Quitting with an update staged installs it too.
//!
//! A build with no channel — `cargo run`, the tests — never updates.

use std::path::PathBuf;
use std::time::Duration;

// Downloading, verifying and swapping a build: desktop only (ADR-0084). The signature check and
// the swap are `nport_core::update`'s, shared with the CLI (ADR-0101).
#[cfg(feature = "native")]
pub mod install;
#[cfg(feature = "native")]
pub use nport_core::update as manifest;

/// The channel this build follows; `None` in a build that does not update itself.
pub const CHANNEL: Option<&str> = option_env!("NPORT_DESKTOP_CHANNEL");

/// How often a running app looks again. It also looks once at every launch.
pub const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// What this process would update, when it updates at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub channel: String,
    /// The `.app` bundle on macOS, the executable elsewhere.
    pub installed: PathBuf,
}

#[cfg(feature = "native")]
impl Target {
    /// This process's own target: a channel compiled in, and an installed app it can find.
    pub fn from_env() -> Option<Target> {
        let channel = CHANNEL?;
        let exe = std::env::current_exe().ok()?;
        Some(Target {
            channel: channel.to_owned(),
            installed: install::installed(&exe, install::OS)?,
        })
    }
}

/// Where the updater is, as the sidebar shows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Status {
    /// This build does not update itself.
    #[default]
    Off,
    UpToDate,
    Downloading {
        version: String,
    },
    /// Verified and unpacked beside the installed app; installs once no tunnel is running.
    Ready {
        version: String,
    },
    Installing {
        version: String,
    },
    /// The installed app's folder cannot be written, so the user installs this one by hand.
    Manual {
        version: String,
        page: String,
    },
    /// A package manager owns the installed copy (the `.deb`), so this one is only announced: the
    /// system's own updates install it.
    Managed {
        version: String,
    },
    /// The last check failed. The next one tries again.
    Failed,
}

/// Whether to swap the staged update in now: one is staged and nothing would be cut off.
pub fn should_install(status: &Status, tunnels_running: bool) -> bool {
    matches!(status, Status::Ready { .. }) && !tunnels_running
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
