//! The desktop's half of installing a build: which thing on disk is the app, what in an archive is
//! the new one, and starting it again. Unpacking and swapping are `nport_core::update::install`'s,
//! shared with the CLI.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub use nport_core::update::install::{OS, Os, clean, retired, staging, swap};

/// The app at the root of an unpacked archive: the one `.app` on macOS (a staging build is
/// `NPort Staging.app`), the executable by name elsewhere.
fn payload(dir: &Path, os: Os) -> Option<PathBuf> {
    match os {
        Os::Mac => std::fs::read_dir(dir)
            .ok()?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| path.extension().is_some_and(|ext| ext == "app")),
        Os::Windows => Some(dir.join("nport-desktop.exe")).filter(|path| path.exists()),
        Os::Linux => Some(dir.join("nport-desktop")).filter(|path| path.exists()),
    }
}

/// The thing to replace, from the running executable: the enclosing `.app` on macOS, the
/// executable itself elsewhere. `None` on macOS outside a bundle — a `cargo run`, nothing to update.
pub fn installed(exe: &Path, os: Os) -> Option<PathBuf> {
    match os {
        Os::Mac => exe
            .ancestors()
            .find(|dir| dir.extension().is_some_and(|ext| ext == "app"))
            .map(Path::to_path_buf),
        Os::Windows | Os::Linux => Some(exe.to_path_buf()),
    }
}

/// Unpacks `archive` beside `installed` and returns the new app inside the staging folder.
///
/// # Errors
///
/// As [`nport_core::update::install::stage`].
pub fn stage(archive: &Path, installed: &Path, os: Os) -> io::Result<PathBuf> {
    nport_core::update::install::stage(archive, installed, os, |dir| payload(dir, os))
}

/// Starts the freshly installed app. The caller then closes this one.
///
/// # Errors
///
/// When the process cannot be started.
pub fn relaunch(installed: &Path, os: Os) -> io::Result<()> {
    match os {
        // `-n`: a new instance even though this one, with the same bundle id, is still closing.
        Os::Mac => Command::new("open").arg("-n").arg(installed).spawn()?,
        Os::Windows | Os::Linux => Command::new(installed).spawn()?,
    };
    Ok(())
}

#[cfg(test)]
#[path = "install_tests.rs"]
mod tests;
