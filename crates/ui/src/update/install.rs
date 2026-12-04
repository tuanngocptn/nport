//! Putting a verified build where the installed one is.
//!
//! The build is unpacked into a hidden folder **beside** the installed app, so installing is two
//! renames on one filesystem rather than a copy that can be interrupted half-way: the old app moves
//! aside, the new one moves in, and a failure on the second rename moves the old one back. The app
//! moved aside is deleted on the next launch — Windows will not delete a running executable.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Mac,
    Windows,
    Linux,
}

pub const OS: Os = if cfg!(target_os = "macos") {
    Os::Mac
} else if cfg!(target_os = "windows") {
    Os::Windows
} else {
    Os::Linux
};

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

fn sibling(installed: &Path, suffix: &str) -> PathBuf {
    let name = installed.file_name().map_or_else(
        || "nport".into(),
        |name| name.to_string_lossy().into_owned(),
    );
    installed.with_file_name(format!(".{name}.{suffix}"))
}

/// Where a build is unpacked before it is swapped in.
pub fn staging(installed: &Path) -> PathBuf {
    sibling(installed, "update")
}

/// Where the replaced app waits to be deleted.
pub fn retired(installed: &Path) -> PathBuf {
    sibling(installed, "old")
}

fn remove(path: &Path) -> io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
    }
}

/// Deletes what an earlier update left: the app it replaced, and any half-finished staging.
pub fn clean(installed: &Path) {
    let _ = remove(&retired(installed));
    let _ = remove(&staging(installed));
}

/// Unpacks `archive` beside `installed` and returns the new app inside the staging folder.
///
/// # Errors
///
/// `PermissionDenied` when the installed app's folder cannot be written — the caller tells the user
/// to install by hand — and any other I/O or unpacking failure.
pub fn stage(archive: &Path, installed: &Path, os: Os) -> io::Result<PathBuf> {
    let dir = staging(installed);
    remove(&dir)?;
    std::fs::create_dir(&dir)?;
    let mut command = match os {
        // `ditto` rather than `unzip`: it keeps the bundle's signature and symlinks intact.
        Os::Mac => {
            let mut command = Command::new("ditto");
            command.arg("-x").arg("-k").arg(archive).arg(&dir);
            command
        }
        // Windows 10 and later ship bsdtar, which reads zip.
        Os::Windows => {
            let mut command = Command::new("tar");
            command.arg("-xf").arg(archive).arg("-C").arg(&dir);
            command
        }
        Os::Linux => {
            let mut command = Command::new("tar");
            command.arg("-xzf").arg(archive).arg("-C").arg(&dir);
            command
        }
    };
    let status = command.status()?;
    if !status.success() {
        return Err(io::Error::other(format!("unpacking failed: {status}")));
    }
    payload(&dir, os)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the archive does not hold the app"))
}

/// Moves `new` into `installed`'s place. The old app is left at [`retired`]; on failure it is put
/// back where it was.
///
/// # Errors
///
/// When either rename fails.
pub fn swap(installed: &Path, new: &Path) -> io::Result<()> {
    let old = retired(installed);
    remove(&old)?;
    std::fs::rename(installed, &old)?;
    if let Err(error) = std::fs::rename(new, installed) {
        let _ = std::fs::rename(&old, installed);
        return Err(error);
    }
    let _ = remove(&staging(installed));
    Ok(())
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
