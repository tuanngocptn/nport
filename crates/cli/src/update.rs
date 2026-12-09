//! The CLI updates from the same kind of signed manifest as the desktop app (ADR-0101).
//!
//! **Who may replace the binary is the whole question.** A copy Homebrew, apt, winget or npm installed
//! belongs to that package manager: overwriting it would leave the manager believing in a version
//! that is not there. So such a copy is only ever *told* its manager's command. Only a copy installed
//! by download replaces itself, with `nport --update`.
//!
//! The check that feeds the notice runs at most once a day, after the tunnel is up, and a failure is
//! silent: nobody started a tunnel to read about the network being down twice.
//!
//! A build with no channel (`NPORT_CLI_CHANNEL`, set by `release-cli.yml`) never looks at all, so a
//! `cargo run` stays quiet.

use std::io;
use std::path::{Path, PathBuf};

use nport_contract::ErrorCode;
use nport_core::api::ApiError;
use nport_core::update::{self, Manifest, Product, install};

/// The channel this build follows; `None` in a build that was not released.
pub const CHANNEL: Option<&str> = option_env!("NPORT_CLI_CHANNEL");

/// This binary's version — what `--version` prints.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How long a check's answer is reused before the next run asks again.
pub const CHECK_EVERY_SECS: u64 = 24 * 60 * 60;

/// Who installed this copy, which decides who may replace it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Install {
    Homebrew,
    Apt,
    Winget,
    /// Anywhere under `node_modules`, where npm and pnpm put the `nport` shim's platform package
    /// (ADR-0102). Not tied to the package's scope, which has already changed once.
    Npm,
    /// A binary from the releases page: the only kind that replaces itself.
    Download,
}

impl Install {
    /// Judged from the executable's resolved path, which is where each manager puts it.
    #[must_use]
    pub fn of(exe: &Path) -> Self {
        let path = exe.to_string_lossy().replace('\\', "/");
        if path.contains("/Cellar/") || path.contains("/linuxbrew/") {
            Self::Homebrew
        } else if path == "/usr/bin/nport" {
            Self::Apt
        } else if path.to_ascii_lowercase().contains("/winget/") {
            Self::Winget
        } else if path.contains("/node_modules/") {
            Self::Npm
        } else {
            Self::Download
        }
    }

    /// What the user runs to update.
    #[must_use]
    pub const fn command(self) -> &'static str {
        match self {
            Self::Homebrew => "brew upgrade nport",
            Self::Apt => "sudo apt update && sudo apt install --only-upgrade nport",
            Self::Winget => "winget upgrade Tuanngocptn.NPort",
            Self::Npm => "npm install -g nport@latest",
            Self::Download => "nport --update",
        }
    }
}

/// The last check, as `~/.nport/update.json` keeps it: when, and the newest signed version seen.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Checked {
    pub at: u64,
    pub latest: String,
}

impl Checked {
    /// Whether this answer is still fresh at `now`. A clock that went backwards asks again.
    #[must_use]
    pub fn fresh(&self, now: u64) -> bool {
        now >= self.at && now - self.at < CHECK_EVERY_SECS
    }
}

/// The newest version on `channel` whose build for this platform carries a valid signature. A
/// version we could not install is not one to announce.
async fn signed_latest(channel: &str) -> Option<Manifest> {
    let body = nport_core::api::download(&Product::Cli.manifest_url(channel), update::MAX_MANIFEST)
        .await
        .ok()?;
    let manifest: Manifest = serde_json::from_slice(&body).ok()?;
    let key = update::public_key()?;
    manifest
        .verified(Product::Cli, update::target()?, &key)
        .ok()?;
    Some(manifest)
}

/// This binary, resolved, so a Homebrew symlink in `bin/` is judged by the Cellar it points into.
/// Blocking: call it off the async workers.
///
/// # Errors
///
/// When the OS cannot say where this process's executable is.
pub fn this_binary() -> io::Result<PathBuf> {
    std::env::current_exe().and_then(std::fs::canonicalize)
}

/// A newer version to mention, if there is one, and how this copy was installed — which decides
/// the command the notice names. Reads and refreshes the cache at `cache`; every failure is `None`.
pub async fn newer(cache: Option<PathBuf>, now: u64) -> Option<(String, Install)> {
    let channel = CHANNEL?;
    let read = cache.clone();
    let (cached, installed) = tokio::task::spawn_blocking(move || {
        let cached = read
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice::<Checked>(&bytes).ok());
        let installed = this_binary().map_or(Install::Download, |exe| Install::of(&exe));
        (cached, installed)
    })
    .await
    .ok()?;

    let latest = match cached {
        Some(checked) if checked.fresh(now) => checked.latest,
        _ => {
            // A failed check is remembered as "nothing newer" too, so a missing manifest or a
            // network that is down costs one request a day rather than one per tunnel.
            let latest = signed_latest(channel)
                .await
                .map_or_else(|| VERSION.to_owned(), |manifest| manifest.version);
            let checked = Checked {
                at: now,
                latest: latest.clone(),
            };
            if let (Some(path), Ok(json)) = (cache, serde_json::to_vec(&checked)) {
                // Best effort: a cache that cannot be written only means asking again next run.
                let _ = tokio::task::spawn_blocking(move || {
                    if let Some(dir) = path.parent() {
                        std::fs::create_dir_all(dir)?;
                    }
                    std::fs::write(path, json)
                })
                .await;
            }
            latest
        }
    };
    update::is_newer(VERSION, &latest).then_some((latest, installed))
}

/// What `nport --update` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Not a released build: nothing to compare against.
    Unreleased,
    /// A package manager owns this copy; it gets that manager's command.
    Managed(Install),
    UpToDate(String),
    Updated(String),
}

/// Why `nport --update` failed. Always [`ErrorCode::UpdateFailed`]; the reason is the technical
/// detail the renderer puts in parentheses, like the config and port failures.
#[derive(Debug, thiserror::Error)]
#[error("{reason}")]
pub struct Failed {
    pub reason: String,
}

impl Failed {
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        ErrorCode::UpdateFailed
    }

    fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }

    /// A download that failed. `ApiError`'s own words are about the control plane, which a GitHub
    /// release is not, so this says what actually happened.
    fn fetching(what: &str, error: &ApiError) -> Self {
        Self::new(match error {
            ApiError::Refused { status, .. } => format!("fetching {what}: HTTP {status}"),
            ApiError::Unreachable(source) => format!("fetching {what}: {source}"),
            ApiError::Malformed(source) => format!("fetching {what}: {source}"),
            ApiError::Backend => format!("fetching {what}: not a URL"),
        })
    }
}

/// The new binary at the root of an unpacked release archive (`scripts/release/package-cli.sh`).
fn payload(dir: &Path) -> Option<PathBuf> {
    let name = if cfg!(windows) { "nport.exe" } else { "nport" };
    Some(dir.join(name)).filter(|path| path.exists())
}

/// Replaces this binary with the newest signed release. `temp` is where the archive is written
/// while it is unpacked.
///
/// # Errors
///
/// [`Failed`] when the manifest cannot be read, a signature or hash does not match, or the binary
/// cannot be replaced. The installed copy is unchanged in every one of those cases.
pub async fn self_update(temp: PathBuf) -> Result<Outcome, Failed> {
    let Some(channel) = CHANNEL else {
        return Ok(Outcome::Unreleased);
    };
    let exe = tokio::task::spawn_blocking(|| {
        let exe = this_binary()?;
        if Install::of(&exe) == Install::Download {
            // What an earlier update left: on Windows the replaced binary cannot be deleted while
            // it runs.
            install::clean(&exe);
        }
        Ok::<_, io::Error>(exe)
    })
    .await
    .map_err(|error| Failed::new(error.to_string()))?
    .map_err(|error| Failed::new(format!("cannot find this binary: {error}")))?;
    let installed = Install::of(&exe);
    if installed != Install::Download {
        return Ok(Outcome::Managed(installed));
    }

    let body = nport_core::api::download(&Product::Cli.manifest_url(channel), update::MAX_MANIFEST)
        .await
        .map_err(|error| Failed::fetching("the release manifest", &error))?;
    let manifest: Manifest = serde_json::from_slice(&body)
        .map_err(|error| Failed::new(format!("the release manifest is malformed: {error}")))?;
    if !update::is_newer(VERSION, &manifest.version) {
        return Ok(Outcome::UpToDate(VERSION.to_owned()));
    }
    let (Some(target), Some(key)) = (update::target(), update::public_key()) else {
        return Err(Failed::new("no release is built for this platform"));
    };
    let artifact = manifest
        .verified(Product::Cli, target, &key)
        .map_err(|error| Failed::new(error.to_string()))?;
    let build = nport_core::api::download(&artifact.url, nport_core::api::MAX_DOWNLOAD)
        .await
        .map_err(|error| Failed::fetching(&artifact.url, &error))?;
    update::check_bytes(artifact, &build).map_err(|error| Failed::new(error.to_string()))?;

    // The archive's own name, so unpacking picks the tool by its extension.
    let name = artifact
        .url
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or("nport-update.tar.gz")
        .to_owned();
    let page = manifest.page.clone();
    let swapped = tokio::task::spawn_blocking(move || -> io::Result<()> {
        let archive = temp.join(format!("nport-{}-{name}", std::process::id()));
        std::fs::write(&archive, &build)?;
        let staged = install::stage(&archive, &exe, install::OS, payload);
        let _ = std::fs::remove_file(&archive);
        install::swap(&exe, &staged?)
    })
    .await
    .map_err(|error| Failed::new(error.to_string()))?;

    match swapped {
        Ok(()) => Ok(Outcome::Updated(manifest.version)),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => Err(Failed::new(format!(
            "this folder is not writable; download it from {page}"
        ))),
        Err(error) => Err(Failed::new(error.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_managers_copy_is_recognised_by_where_it_lives() {
        for (path, expected) in [
            (
                "/opt/homebrew/Cellar/nport/3.1.0/bin/nport",
                Install::Homebrew,
            ),
            ("/usr/local/Cellar/nport/3.1.0/bin/nport", Install::Homebrew),
            (
                "/home/linuxbrew/.linuxbrew/Cellar/nport/3.1.0/bin/nport",
                Install::Homebrew,
            ),
            ("/usr/bin/nport", Install::Apt),
            (
                r"C:\Users\me\AppData\Local\Microsoft\WinGet\Packages\Tuanngocptn.NPort_Microsoft.Winget.Source_8wekyb3d8bbwe\nport.exe",
                Install::Winget,
            ),
            (
                r"\\?\C:\Program Files\WinGet\Packages\Tuanngocptn.NPort\nport.exe",
                Install::Winget,
            ),
            (
                "/usr/local/lib/node_modules/nport/node_modules/@tuanngocptn/cli-darwin-arm64/nport",
                Install::Npm,
            ),
            (
                "/home/me/.local/share/pnpm/global/5/node_modules/.pnpm/@tuanngocptn+cli-linux-x64@3.0.4/node_modules/@tuanngocptn/cli-linux-x64/nport",
                Install::Npm,
            ),
            (
                r"C:\Users\me\AppData\Roaming\npm\node_modules\nport\node_modules\@tuanngocptn\cli-win32-x64\nport.exe",
                Install::Npm,
            ),
            // The scope the platform packages were first meant to have.
            (
                "/usr/local/lib/node_modules/nport/node_modules/@nport/cli-darwin-arm64/nport",
                Install::Npm,
            ),
            ("/usr/local/bin/nport", Install::Download),
            ("/home/me/.local/bin/nport", Install::Download),
            (r"C:\tools\nport.exe", Install::Download),
        ] {
            assert_eq!(Install::of(Path::new(path)), expected, "{path}");
        }
    }

    #[test]
    fn only_a_downloaded_copy_is_told_to_update_itself() {
        assert_eq!(Install::Download.command(), "nport --update");
        for managed in [
            Install::Homebrew,
            Install::Apt,
            Install::Winget,
            Install::Npm,
        ] {
            assert!(!managed.command().contains("nport --update"), "{managed:?}");
        }
    }

    #[test]
    fn a_check_is_reused_for_a_day_and_never_from_the_future() {
        let checked = Checked {
            at: 1_000_000,
            latest: "3.1.0".into(),
        };
        assert!(checked.fresh(1_000_000));
        assert!(checked.fresh(1_000_000 + CHECK_EVERY_SECS - 1));
        assert!(!checked.fresh(1_000_000 + CHECK_EVERY_SECS));
        assert!(!checked.fresh(999_999));
    }

    #[test]
    fn the_payload_is_the_binary_at_the_archives_root() {
        let dir = std::env::temp_dir().join(format!("nport-cli-payload-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        assert_eq!(payload(&dir), None);
        let name = if cfg!(windows) { "nport.exe" } else { "nport" };
        std::fs::write(dir.join(name), "bin").expect("write");
        assert_eq!(payload(&dir), Some(dir.join(name)));
    }
}
