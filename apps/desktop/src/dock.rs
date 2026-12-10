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
    pub fn hand_off() -> bool {
        let me = NSRunningApplication::currentApplication();
        let Some(id) = me.bundleIdentifier() else {
            return false;
        };
        let other = NSRunningApplication::runningApplicationsWithBundleIdentifier(&id)
            .iter()
            .find(|app| *app != me && !app.isTerminated());
        other.is_some_and(|app| {
            app.activateWithOptions(NSApplicationActivationOptions::empty());
            true
        })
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
