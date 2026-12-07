//! Putting a verified build where the installed one is.
//!
//! The build is unpacked into a hidden folder **beside** the installed copy, so installing is two
//! renames on one filesystem rather than a copy that can be interrupted half-way: the old copy moves
//! aside, the new one moves in, and a failure on the second rename moves the old one back. The copy
//! moved aside is deleted later — Windows will not delete a running executable.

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

fn sibling(installed: &Path, suffix: &str) -> PathBuf {
    let name = installed.file_name().map_or_else(
        || "nport".into(),
        |name| name.to_string_lossy().into_owned(),
    );
    installed.with_file_name(format!(".{name}.{suffix}"))
}

/// Where a build is unpacked before it is swapped in.
#[must_use]
pub fn staging(installed: &Path) -> PathBuf {
    sibling(installed, "update")
}

/// Where the replaced copy waits to be deleted.
#[must_use]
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

/// Deletes what an earlier update left: the copy it replaced, and any half-finished staging.
pub fn clean(installed: &Path) {
    let _ = remove(&retired(installed));
    let _ = remove(&staging(installed));
}

/// Unpacks `archive` beside `installed` and returns what `payload` finds in the staging folder.
///
/// The tool follows the archive, not the platform: a `.zip` is `ditto` on macOS (it keeps a bundle's
/// signature and symlinks intact) and bsdtar elsewhere (Windows 10 and later ship it), and anything
/// else is a gzipped tarball.
///
/// # Errors
///
/// `PermissionDenied` when the installed copy's folder cannot be written — the caller tells the user
/// to install by hand — `NotFound` when `payload` finds nothing, and any other I/O or unpacking
/// failure.
pub fn stage(
    archive: &Path,
    installed: &Path,
    os: Os,
    payload: impl FnOnce(&Path) -> Option<PathBuf>,
) -> io::Result<PathBuf> {
    let dir = staging(installed);
    remove(&dir)?;
    std::fs::create_dir(&dir)?;
    let zip = archive.extension().is_some_and(|ext| ext == "zip");
    let mut command = if zip && os == Os::Mac {
        let mut command = Command::new("ditto");
        command.arg("-x").arg("-k").arg(archive).arg(&dir);
        command
    } else {
        let mut command = Command::new("tar");
        command
            .arg(if zip { "-xf" } else { "-xzf" })
            .arg(archive)
            .arg("-C")
            .arg(&dir);
        command
    };
    let status = command.status()?;
    if !status.success() {
        return Err(io::Error::other(format!("unpacking failed: {status}")));
    }
    payload(&dir)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the archive does not hold the app"))
}

/// Moves `new` into `installed`'s place. The old copy is left at [`retired`]; on failure it is put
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

#[cfg(test)]
#[path = "install_tests.rs"]
mod tests;
