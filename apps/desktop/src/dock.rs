//! The Dock icon follows the window: closing to the menu bar takes the app out of the Dock and
//! Cmd-Tab, and opening it again (the menu bar's Open, or launching it from Applications) brings it
//! back. Only macOS keeps an icon for a windowless app; elsewhere these do nothing. A second launch
//! hands off to the copy already running rather than starting another.

#[cfg(target_os = "macos")]
mod imp {
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{
        NSApplication, NSApplicationActivationOptions, NSApplicationActivationPolicy,
        NSRunningApplication,
    };

    fn app() -> Option<Retained<NSApplication>> {
        MainThreadMarker::new().map(NSApplication::sharedApplication)
    }

    /// Out of the Dock, and deactivated, so a later launch from Finder is an activation to notice.
    pub fn hide() {
        if let Some(app) = app() {
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
            app.hide(None);
        }
    }

    pub fn show() {
        if let Some(app) = app() {
            app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
            // `activate` is macOS 14+; this one works on every version the app supports.
            #[allow(deprecated)]
            app.activateIgnoringOtherApps(true);
        }
    }

    /// Brings forward another running copy of this app and says whether there was one. `open` hands a
    /// launch to the running app only when it is the same bundle on disk: a second copy elsewhere, or
    /// one reinstalled over the running app, starts a new process, and while the old one sits in the
    /// menu bar with no Dock icon nobody can tell. Activating it opens its window.
    ///
    /// **A copy whose executable is gone is ended, not handed to.** Opened from the DMG and left
    /// running after the DMG was ejected, it spun at full CPU with no window for a day, and every
    /// launch from Applications handed off to it and quit, so the app would not open at all.
    pub fn hand_off() -> bool {
        let me = NSRunningApplication::currentApplication();
        let Some(id) = me.bundleIdentifier() else {
            return false;
        };
        let mut handed = false;
        for app in NSRunningApplication::runningApplicationsWithBundleIdentifier(&id) {
            if app == me || app.isTerminated() {
                continue;
            }
            let executable = app.executableURL().and_then(|url| url.path());
            if super::is_stale(executable.map(|p| p.to_string()).as_deref()) {
                app.forceTerminate();
            } else if !handed {
                app.activateWithOptions(NSApplicationActivationOptions::empty());
                handed = true;
            }
        }
        handed
    }

    /// Something activated the app while it had no window: Finder, Spotlight, `open -a`, or another
    /// copy handing off. A menu bar click does not activate it. Not hidden counts too, because an
    /// activation can be over before the next look while the unhide it brings stays.
    pub fn activated() -> bool {
        app().is_some_and(|app| app.isActive() || !app.isHidden())
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn hide() {}
    pub fn show() {}
    pub fn activated() -> bool {
        false
    }
    pub fn hand_off() -> bool {
        false
    }
}

pub use imp::{activated, hand_off, hide, show};

/// Whether a running copy's executable has gone from disk: its volume was ejected, or the file was
/// deleted. Such a copy can page in no more of its own code. An unknown path is not stale.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn is_stale(executable: Option<&str>) -> bool {
    executable.is_some_and(|path| !std::path::Path::new(path).exists())
}

#[cfg(test)]
mod tests {
    use super::is_stale;

    #[test]
    fn unknown_executable_is_not_stale() {
        assert!(!is_stale(None));
    }

    #[test]
    fn existing_executable_is_not_stale() {
        let exe = std::env::current_exe().unwrap();
        assert!(!is_stale(exe.to_str()));
    }

    #[test]
    fn vanished_executable_is_stale() {
        // A file that existed and was then removed: what an ejected DMG leaves behind.
        let path = std::env::temp_dir().join(format!("nport-dock-stale-{}", std::process::id()));
        std::fs::write(&path, b"").unwrap();
        assert!(!is_stale(path.to_str()));
        std::fs::remove_file(&path).unwrap();
        assert!(is_stale(path.to_str()));
    }
}
