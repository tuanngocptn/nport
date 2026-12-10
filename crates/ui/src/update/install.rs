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

/// Whether the system's package manager owns the installed copy: on Linux, anything under `/usr`,
/// where the `.deb` puts it. apt updates it, so the app only says a newer version is out.
pub fn managed(installed: &Path, os: Os) -> bool {
    os == Os::Linux && installed.starts_with("/usr")
}

/// Whether the bundle runs from somewhere it cannot stay: the disk image it came in, or the
/// read-only copy App Translocation runs a quarantined app from. It can neither update nor launch
/// at login from there.
// shortcut: an app kept on an external disk under /Volumes is offered the move too ("Not now"
// dismisses it per launch); check the volume is read-only if anyone runs it that way.
pub fn needs_move(app: &Path) -> bool {
    app.starts_with("/Volumes")
        || app
            .components()
            .any(|part| part.as_os_str() == "AppTranslocation")
}

/// Copies the bundle into `dir` and returns the copy. It is copied beside its final place first,
/// then swapped in, so an older copy already there is replaced whole or kept on failure.
///
/// # Errors
///
/// When `dir` cannot be written, `ditto` fails, or the swap does.
pub fn move_into(app: &Path, dir: &Path) -> io::Result<PathBuf> {
    let name = app
        .file_name()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    let target = dir.join(name);
    let copy = staging(&target);
    clean(&target);
    // `ditto` keeps the bundle's signature, symlinks and extended attributes, as `stage` relies on.
    let status = Command::new("ditto").arg(app).arg(&copy).status()?;
    if !status.success() {
        clean(&target);
        return Err(io::Error::other(format!("ditto failed: {status}")));
    }
    let placed = if target.exists() {
        swap(&target, &copy)
    } else {
        std::fs::rename(&copy, &target)
    };
    clean(&target);
    placed.map(|()| target)
}

/// Moves the bundle to `/Applications`, or to `~/Applications` when that cannot be written, and
/// starts the copy. The caller then closes this one.
///
/// # Errors
///
/// When neither folder takes the copy, or it cannot be started.
pub fn move_to_applications(app: &Path, home: Option<&Path>) -> io::Result<PathBuf> {
    let moved = move_into(app, Path::new("/Applications")).or_else(|first| {
        let mine = home.ok_or(first)?.join("Applications");
        std::fs::create_dir_all(&mine)?;
        move_into(app, &mine)
    })?;
    relaunch(&moved, Os::Mac)?;
    Ok(moved)
}

/// Unpacks `archive` beside `installed` and returns the new app inside the staging folder.
///
/// # Errors
///
/// As [`nport_core::update::install::stage`].
pub fn stage(archive: &Path, installed: &Path, os: Os) -> io::Result<PathBuf> {
    nport_core::update::install::stage(archive, installed, os, |dir| payload(dir, os))
}

/// Passed to the freshly installed app, which would otherwise hand off to this one, still closing.
pub const RELAUNCHED: &str = "--relaunched";

/// Starts the freshly installed app. The caller then closes this one.
///
/// # Errors
///
/// When the process cannot be started.
pub fn relaunch(installed: &Path, os: Os) -> io::Result<()> {
    match os {
        // `-n`: a new instance even though this one, with the same bundle id, is still closing.
        Os::Mac => Command::new("open")
            .arg("-n")
            .arg(installed)
            .args(["--args", RELAUNCHED])
            .spawn()?,
        Os::Windows | Os::Linux => Command::new(installed).spawn()?,
    };
    Ok(())
}

#[cfg(test)]
#[path = "install_tests.rs"]
mod tests;
