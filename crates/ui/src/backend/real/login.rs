//! Launch at login (spec §3.6): one per-user entry the OS reads at login, and no helper app — a
//! LaunchAgent on macOS, an XDG autostart entry on Linux, an `HKCU\…\Run` value on Windows.
//!
//! On macOS and Linux "on" means the file exists **with exactly what this app would write**, so a
//! staging build, or a copy the user has moved, reads as off, and turning it on rewrites the entry
//! for this copy.

use std::io;
use std::path::{Path, PathBuf};

use crate::update::install::Os;

/// The old Tauri app's identifier, as the data dir uses it.
const LABEL: &str = "link.nport.desktop";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoginItem {
    /// A file whose contents are the whole entry.
    File { path: PathBuf, contents: String },
    /// The `NPort` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
    Run { command: String },
}

impl LoginItem {
    /// The entry for `app`: the `.app` bundle on macOS, the executable elsewhere. `None` when the
    /// home cannot be found, or the path cannot be written into the entry as it is.
    pub fn resolve(env: &dyn Fn(&str) -> Option<String>, os: Os, app: &Path) -> Option<LoginItem> {
        let var = |key: &str| env(key).filter(|v| !v.is_empty()).map(PathBuf::from);
        let app = app.to_str()?;
        Some(match os {
            Os::Mac => LoginItem::File {
                path: var("HOME")?
                    .join("Library/LaunchAgents")
                    .join(format!("{LABEL}.plist")),
                contents: launch_agent(app),
            },
            Os::Linux => {
                // shortcut: a path needing Exec= escaping is refused rather than escaped; none of
                // the packaged install paths has one.
                if app.contains(['"', '`', '$', '\\', '%', '\n']) {
                    return None;
                }
                let config = var("XDG_CONFIG_HOME")
                    .filter(|dir| dir.is_absolute())
                    .or_else(|| Some(var("HOME")?.join(".config")))?;
                LoginItem::File {
                    path: config.join("autostart").join(format!("{LABEL}.desktop")),
                    contents: format!(
                        "[Desktop Entry]\nType=Application\nName=NPort\nExec=\"{app}\"\nX-GNOME-Autostart-enabled=true\n"
                    ),
                }
            }
            Os::Windows => LoginItem::Run {
                command: format!("\"{app}\""),
            },
        })
    }

    pub fn enabled(&self) -> bool {
        match self {
            LoginItem::File { path, contents } => {
                std::fs::read_to_string(path).is_ok_and(|on_disk| on_disk == *contents)
            }
            LoginItem::Run { command } => run_value().is_some_and(|value| value == *command),
        }
    }

    /// # Errors
    ///
    /// When the entry cannot be written or removed.
    pub fn set(&self, on: bool) -> io::Result<()> {
        match (self, on) {
            (LoginItem::File { path, contents }, true) => {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                std::fs::write(path, contents)
            }
            (LoginItem::File { path, .. }, false) => match std::fs::remove_file(path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            },
            (LoginItem::Run { command }, on) => set_run_value(on.then_some(command.as_str())),
        }
    }
}

/// `open` rather than the executable, so the app starts as if clicked: one instance, in the Dock.
fn launch_agent(app: &str) -> String {
    let app = app
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{LABEL}</string>
  <key>ProgramArguments</key>
  <array><string>/usr/bin/open</string><string>{app}</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#
    )
}

#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(windows)]
fn run_value() -> Option<String> {
    windows_registry::CURRENT_USER
        .open(RUN_KEY)
        .ok()?
        .get_string("NPort")
        .ok()
}

#[cfg(windows)]
fn set_run_value(command: Option<&str>) -> io::Result<()> {
    let key = windows_registry::CURRENT_USER
        .create(RUN_KEY)
        .map_err(io::Error::other)?;
    match command {
        Some(command) => key.set_string("NPort", command),
        // Removing a value that is not there is already "off".
        None => key.remove_value("NPort").or_else(|error| {
            if key.get_value("NPort").is_err() {
                Ok(())
            } else {
                Err(error)
            }
        }),
    }
    .map_err(io::Error::other)
}

#[cfg(not(windows))]
fn run_value() -> Option<String> {
    None
}

#[cfg(not(windows))]
fn set_run_value(_: Option<&str>) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
#[path = "login_tests.rs"]
mod tests;
